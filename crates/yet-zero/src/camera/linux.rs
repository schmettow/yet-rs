// SPDX-License-Identifier: GPL-3.0-only

//! Linux camera adapter using `linuxvideo`.
//!
//! `linuxvideo` talks to V4L2 through `libc` only: no bindgen, no libclang and
//! no C compiler. The adapter opens the device inside the capture thread, so
//! the stream is created, read and dropped on one thread.

use std::path::Path;
use std::sync::Arc;

use linuxvideo::format::{PixFormat, PixelFormat as V4l2PixelFormat};
use linuxvideo::{BufType, CapabilityFlags, Device, Fract};

use yet_core::GrayFrame;

use super::convert::{gray_to_gray, mjpeg_to_gray, yuyv_to_gray};
use super::{
    CameraError, CameraInfo, CameraSource, CaptureConfig, Counters, PixelFormat, PreferredFormat,
};

pub(super) fn open(
    config: &CaptureConfig,
    counters: Arc<Counters>,
) -> Result<Box<dyn CameraSource>, CameraError> {
    let mut device_path = format!("/dev/video{}", config.device);
    let mut probe = open_device(&device_path)?;

    // A UVC camera exposes a video-capture node and a metadata node. If the
    // configured index names the latter, follow the capture node of the same
    // physical camera instead of reporting an empty format list.
    if !can_capture(&probe) {
        if let Some(capture) = companion_capture(&probe, &device_path) {
            device_path = capture;
            probe = open_device(&device_path)?;
        }
    }

    if !can_capture(&probe) {
        return Err(CameraError::NotCapture {
            device: device_path,
            available: capture_devices(),
        });
    }

    let name = probe
        .capabilities()
        .map(|capabilities| capabilities.card().to_owned())
        .unwrap_or_default();

    let mut available = Vec::new();
    for format in probe.formats(BufType::VIDEO_CAPTURE).flatten() {
        available.push(format.pixel_format());
    }
    drop(probe);

    let candidates = candidates(config.format, &available);
    if candidates.is_empty() {
        return Err(CameraError::NoFormat {
            device: device_path,
            available: available
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", "),
        });
    }

    let mut last_error = None;
    for format in candidates {
        match open_with(&device_path, &name, config, format, Arc::clone(&counters)) {
            Ok(camera) => return Ok(Box::new(camera)),
            Err(error) => last_error = Some(error),
        }
    }

    Err(last_error.unwrap_or_else(|| CameraError::NoFormat {
        device: device_path,
        available: String::new(),
    }))
}

fn open_device(device_path: &str) -> Result<Device, CameraError> {
    Device::open(device_path).map_err(|error| CameraError::Open {
        device: device_path.to_owned(),
        message: error.to_string(),
    })
}

/// Whether the node exposes video capture.
///
/// A failed capability query is treated as capturable so that negotiation
/// reports the driver's own error instead of a misleading node-kind error.
fn can_capture(device: &Device) -> bool {
    let Ok(capabilities) = device.capabilities() else {
        return true;
    };
    let flags = capabilities.device_capabilities();
    flags.contains(CapabilityFlags::VIDEO_CAPTURE)
        || flags.contains(CapabilityFlags::VIDEO_CAPTURE_MPLANE)
}

/// The capture node belonging to the same physical camera as `probe`.
fn companion_capture(probe: &Device, own_path: &str) -> Option<String> {
    let capabilities = probe.capabilities().ok()?;
    let bus = capabilities.bus_info().to_owned();
    let own_index = super::video_index(Path::new(own_path))?;

    let mut candidates = Vec::new();
    for entry in linuxvideo::list().ok()? {
        let Ok(device) = entry else {
            continue;
        };
        let Ok(capabilities) = device.capabilities() else {
            continue;
        };
        let Ok(path) = device.path() else {
            continue;
        };
        let Some(index) = super::video_index(&path) else {
            continue;
        };
        let flags = capabilities.device_capabilities();
        let capture = flags.contains(CapabilityFlags::VIDEO_CAPTURE)
            || flags.contains(CapabilityFlags::VIDEO_CAPTURE_MPLANE);
        candidates.push((index, capabilities.bus_info().to_owned(), capture));
    }

    companion_index(own_index, &bus, &candidates).map(|index| format!("/dev/video{index}"))
}

fn companion_index(own: u32, bus: &str, candidates: &[(u32, String, bool)]) -> Option<u32> {
    candidates
        .iter()
        .filter(|(index, candidate_bus, capture)| *index != own && *capture && candidate_bus == bus)
        .map(|(index, _, _)| *index)
        .min()
}

/// Comma-separated list of capture devices for diagnostics.
fn capture_devices() -> String {
    let mut found = Vec::new();
    if let Ok(entries) = linuxvideo::list() {
        for entry in entries.flatten() {
            let Ok(capabilities) = entry.capabilities() else {
                continue;
            };
            let flags = capabilities.device_capabilities();
            if !flags.contains(CapabilityFlags::VIDEO_CAPTURE)
                && !flags.contains(CapabilityFlags::VIDEO_CAPTURE_MPLANE)
            {
                continue;
            }
            let Ok(path) = entry.path() else {
                continue;
            };
            let Some(index) = super::video_index(&path) else {
                continue;
            };
            found.push((
                index,
                format!("{} ({})", path.display(), capabilities.card().trim()),
            ));
        }
    }
    found.sort_by_key(|(index, _)| *index);
    if found.is_empty() {
        "none found".to_owned()
    } else {
        found
            .into_iter()
            .map(|(_, label)| label)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn open_with(
    device_path: &str,
    name: &str,
    config: &CaptureConfig,
    format: V4l2PixelFormat,
    counters: Arc<Counters>,
) -> Result<LinuxCamera, CameraError> {
    let device = Device::open(device_path).map_err(|error| CameraError::Open {
        device: device_path.to_owned(),
        message: error.to_string(),
    })?;
    let capture = device
        .video_capture(PixFormat::new(config.width, config.height, format))
        .map_err(|error| CameraError::Open {
            device: device_path.to_owned(),
            message: error.to_string(),
        })?;

    let negotiated = capture.format();
    let width = negotiated.width();
    let height = negotiated.height();
    let stride = negotiated.bytes_per_line();
    let pixel_format = to_pixel_format(negotiated.pixel_format())?;
    let fps = capture
        .set_frame_interval(Fract::new(1, config.fps))
        .ok()
        .and_then(|interval| {
            let numerator = interval.numerator();
            let denominator = interval.denominator();
            (numerator != 0).then_some(denominator as f32 / numerator as f32)
        });

    let stream = capture.into_stream().map_err(|error| CameraError::Open {
        device: device_path.to_owned(),
        message: error.to_string(),
    })?;

    Ok(LinuxCamera {
        stream,
        info: CameraInfo {
            device: device_path.to_owned(),
            name: name.to_owned(),
            width,
            height,
            stride,
            fps,
            format: pixel_format,
        },
        counters,
    })
}

fn candidates(requested: PreferredFormat, available: &[V4l2PixelFormat]) -> Vec<V4l2PixelFormat> {
    let mut ordered = Vec::new();
    let mut push = |format: V4l2PixelFormat| {
        if available.contains(&format) && !ordered.contains(&format) {
            ordered.push(format);
        }
    };

    match requested {
        PreferredFormat::Auto => {
            for format in grey_formats() {
                push(format);
            }
            push(V4l2PixelFormat::YUYV);
            push(V4l2PixelFormat::MJPG);
            push(V4l2PixelFormat::JPEG);
        }
        PreferredFormat::Gray => {
            for format in grey_formats() {
                push(format);
            }
        }
        PreferredFormat::Yuyv => push(V4l2PixelFormat::YUYV),
        PreferredFormat::Mjpeg => {
            push(V4l2PixelFormat::MJPG);
            push(V4l2PixelFormat::JPEG);
        }
    }

    ordered
}

fn grey_formats() -> [V4l2PixelFormat; 3] {
    [
        V4l2PixelFormat::from_fourcc(*b"GREY"),
        V4l2PixelFormat::from_fourcc(*b"Y800"),
        V4l2PixelFormat::from_fourcc(*b"Y8  "),
    ]
}

fn to_pixel_format(format: V4l2PixelFormat) -> Result<PixelFormat, CameraError> {
    if format == V4l2PixelFormat::YUYV {
        Ok(PixelFormat::Yuyv)
    } else if format == V4l2PixelFormat::MJPG || format == V4l2PixelFormat::JPEG {
        Ok(PixelFormat::Mjpeg)
    } else if grey_formats().contains(&format) {
        Ok(PixelFormat::Gray)
    } else {
        Err(CameraError::UnsupportedFormat(format.to_string()))
    }
}

struct LinuxCamera {
    stream: linuxvideo::stream::ReadStream,
    info: CameraInfo,
    counters: Arc<Counters>,
}

impl CameraSource for LinuxCamera {
    fn next_frame(&mut self) -> Result<Option<GrayFrame>, CameraError> {
        let Self {
            stream,
            info,
            counters,
        } = self;

        let result = stream.dequeue(|view| {
            if view.is_error() {
                counters.corrupt();
                return Ok(None);
            }

            let bytes: &[u8] = &view;
            let converted = match info.format {
                PixelFormat::Gray => gray_to_gray(bytes, info.width, info.height, info.stride),
                PixelFormat::Yuyv => yuyv_to_gray(bytes, info.width, info.height, info.stride),
                PixelFormat::Mjpeg => mjpeg_to_gray(bytes),
            };

            match converted {
                Ok(frame) if !super::is_blank(&frame) => Ok(Some(frame)),
                Ok(_) | Err(_) => {
                    counters.corrupt();
                    Ok(None)
                }
            }
        });

        result.map_err(|error| CameraError::Read {
            device: info.device.clone(),
            message: error.to_string(),
        })
    }

    fn info(&self) -> &CameraInfo {
        &self.info
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_preference_orders_gray_then_yuyv_then_mjpeg() {
        let available = [
            V4l2PixelFormat::MJPG,
            V4l2PixelFormat::YUYV,
            V4l2PixelFormat::from_fourcc(*b"GREY"),
        ];

        assert_eq!(
            candidates(PreferredFormat::Auto, &available),
            vec![
                V4l2PixelFormat::from_fourcc(*b"GREY"),
                V4l2PixelFormat::YUYV,
                V4l2PixelFormat::MJPG,
            ]
        );
    }

    #[test]
    fn a_metadata_node_follows_the_capture_node_of_its_camera() {
        let candidates = [
            (0, "usb-1".to_owned(), true),
            (1, "usb-1".to_owned(), false),
            (2, "usb-2".to_owned(), true),
        ];

        assert_eq!(companion_index(1, "usb-1", &candidates), Some(0));
        assert_eq!(companion_index(3, "usb-1", &candidates), Some(0));
    }

    #[test]
    fn a_companion_is_not_invented_across_cameras() {
        let candidates = [(0, "usb-1".to_owned(), true), (2, "usb-2".to_owned(), true)];

        assert_eq!(companion_index(1, "usb-3", &candidates), None);
    }

    #[test]
    fn a_forced_format_is_not_replaced() {
        let available = [V4l2PixelFormat::MJPG, V4l2PixelFormat::YUYV];

        assert_eq!(
            candidates(PreferredFormat::Mjpeg, &available),
            vec![V4l2PixelFormat::MJPG]
        );
        assert!(candidates(PreferredFormat::Gray, &available).is_empty());
    }
}
