use super::VRamEncoder;
use crate::{codec::EncoderApi, EncodeInput};
use base::message_proto::{video_frame, VideoFrame};
use hwcodec::{
    common::{DataFormat, Driver, MAX_GOP},
    ffmpeg::AVHWDeviceType,
    ffmpeg_ram::decode::{DecodeContext, Decoder},
    vram::{encode::Encoder, DynamicContext, EncodeContext, FeatureContext},
};
use std::{mem, ptr};
use winapi::{
    shared::{
        dxgi::{CreateDXGIFactory1, IDXGIFactory1},
        dxgiformat::DXGI_FORMAT_B8G8R8A8_UNORM,
        dxgitype::DXGI_SAMPLE_DESC,
        winerror::DXGI_ERROR_NOT_FOUND,
    },
    um::{d3d11::*, d3dcommon::D3D_DRIVER_TYPE_UNKNOWN, unknwnbase::IUnknown},
    Interface,
};

struct Com<T>(*mut T);

impl<T> Drop for Com<T> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { (*(self.0 as *mut IUnknown)).Release() };
        }
    }
}

unsafe fn texture(
    device: *mut ID3D11Device,
    width: u32,
    height: u32,
    shade: u8,
) -> Com<ID3D11Texture2D> {
    let pixels = pixels(width, height, shade);
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_RENDER_TARGET,
        CPUAccessFlags: 0,
        MiscFlags: D3D11_RESOURCE_MISC_SHARED,
    };
    let data = D3D11_SUBRESOURCE_DATA {
        pSysMem: pixels.as_ptr() as _,
        SysMemPitch: width * 4,
        SysMemSlicePitch: 0,
    };
    let mut raw = ptr::null_mut();
    assert_eq!((*device).CreateTexture2D(&desc, &data, &mut raw), 0);
    Com(raw)
}

fn pixels(width: u32, height: u32, shade: u8) -> Vec<u8> {
    [shade, shade, shade, 255].repeat((width * height) as usize)
}

#[test]
#[ignore = "requires a GPU capable of real-time 4K144 encode and decode"]
fn hardware_4k144_encode_decode_throughput() {
    measure_hardware_4k_throughput(144, 576, 144.0);
}

#[test]
#[ignore = "requires a hardware H.264/H.265 GPU; reports throughput without a 144-FPS claim"]
fn hardware_4k_quality_and_throughput() {
    measure_hardware_4k_throughput(60, 180, 0.0);
}

fn measure_hardware_4k_throughput(requested_fps: u32, frame_count: usize, minimum_fps: f64) {
    use crate::{codec::EncoderCfg, vram::VRamEncoderConfig, AdapterDevice};
    use std::time::Instant;

    unsafe {
        let mut raw_factory = ptr::null_mut();
        assert_eq!(
            CreateDXGIFactory1(&IDXGIFactory1::uuidof(), &mut raw_factory),
            0
        );
        let factory = Com(raw_factory as *mut IDXGIFactory1);
        let mut raw_adapter = ptr::null_mut();
        assert_eq!((*factory.0).EnumAdapters1(0, &mut raw_adapter), 0);
        let adapter = Com(raw_adapter);
        let mut desc = mem::zeroed();
        assert_eq!((*adapter.0).GetDesc1(&mut desc), 0);
        let vendor = match desc.VendorId {
            0x10de => Driver::NV,
            0x1002 => Driver::AMF,
            0x8086 => Driver::MFX,
            other => panic!("unsupported GPU vendor {:#x}", other),
        };
        let luid = ((desc.AdapterLuid.HighPart as i64) << 32) | desc.AdapterLuid.LowPart as i64;
        let mut raw_device = ptr::null_mut();
        let mut raw_context = ptr::null_mut();
        assert_eq!(
            D3D11CreateDevice(
                adapter.0 as _,
                D3D_DRIVER_TYPE_UNKNOWN,
                ptr::null_mut(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                ptr::null(),
                0,
                D3D11_SDK_VERSION,
                &mut raw_device,
                ptr::null_mut(),
                &mut raw_context
            ),
            0
        );
        let device = Com(raw_device);
        let context = Com(raw_context);
        let source = texture(device.0, 3840, 2160, 32);
        let mut raw_view = ptr::null_mut();
        assert_eq!(
            (*device.0).CreateRenderTargetView(source.0 as _, ptr::null(), &mut raw_view),
            0
        );
        let view = Com(raw_view);
        let pixel_desc = D3D11_TEXTURE2D_DESC {
            Width: 1,
            Height: 1,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ,
            MiscFlags: 0,
        };
        let mut raw_pixel = ptr::null_mut();
        assert_eq!(
            (*device.0).CreateTexture2D(&pixel_desc, ptr::null(), &mut raw_pixel),
            0
        );
        let pixel = Com(raw_pixel);
        let mut reached_target = false;
        for format in [DataFormat::H264, DataFormat::H265] {
            let config = EncoderCfg::VRAM(VRamEncoderConfig {
                device: AdapterDevice {
                    device: device.0 as _,
                    luid,
                    ..Default::default()
                },
                width: 3840,
                height: 2160,
                quality: 1.5,
                feature: FeatureContext {
                    driver: Driver::FFMPEG,
                    vendor: vendor.clone(),
                    luid,
                    data_format: format,
                },
                keyframe_interval: None,
            });
            let mut encoder = match VRamEncoder::new(config, false) {
                Ok(encoder) => encoder,
                Err(error) => {
                    eprintln!("SKIP unavailable 4K {format:?} encoder: {error}");
                    continue;
                }
            };
            if let Err(error) = encoder.configure_high_refresh_rate(requested_fps) {
                eprintln!("SKIP unavailable {requested_fps}-FPS {format:?} encoder: {error}");
                continue;
            }
            assert_eq!(encoder.ctx.d.framerate, requested_fps as i32);
            let mut decoder = hwcodec::vram::decode::Decoder::new(hwcodec::vram::DecodeContext {
                device: Some(device.0 as _),
                driver: Driver::FFMPEG,
                vendor: vendor.clone(),
                luid,
                data_format: format,
            })
            .unwrap();
            let started = Instant::now();
            let mut encoded_count = 0;
            let mut decoded_count = 0;
            let mut bytes = 0;
            let mut encode_time = std::time::Duration::ZERO;
            let mut decode_time = std::time::Duration::ZERO;
            for index in 0..frame_count {
                let shade = if index % 2 == 0 { 0.1 } else { 0.9 };
                (*context.0).ClearRenderTargetView(view.0, &[shade, shade, shade, 1.0]);
                let encode_started = Instant::now();
                let message = encoder
                    .encode_to_message(EncodeInput::Texture((source.0 as _, 0)), (index as i64) * 1000 / requested_fps as i64)
                    .unwrap();
                encode_time += encode_started.elapsed();
                let packets = match message.union.unwrap() {
                    video_frame::Union::H264s(packets) | video_frame::Union::H265s(packets) => {
                        packets
                    }
                    _ => panic!("unexpected codec"),
                };
                for packet in packets.frames {
                    encoded_count += 1;
                    bytes += packet.data.len();
                    let decode_started = Instant::now();
                    for picture in decoder.decode(&packet.data).unwrap() {
                        assert_eq!((picture.width, picture.height), (3840, 2160));
                        if index < 2 || index == frame_count - 1 {
                            let area = D3D11_BOX {
                                left: 1920,
                                top: 1080,
                                front: 0,
                                right: 1921,
                                bottom: 1081,
                                back: 1,
                            };
                            (*context.0).CopySubresourceRegion(
                                pixel.0 as _,
                                0,
                                0,
                                0,
                                0,
                                picture.texture as _,
                                0,
                                &area,
                            );
                            let mut mapped = mem::zeroed();
                            assert_eq!(
                                (*context.0).Map(pixel.0 as _, 0, D3D11_MAP_READ, 0, &mut mapped),
                                0
                            );
                            let value = *(mapped.pData as *const u8);
                            (*context.0).Unmap(pixel.0 as _, 0);
                            assert!(
                                if index % 2 == 0 {
                                    value < 90
                                } else {
                                    value > 160
                                },
                                "decoded pixels did not change: {}",
                                value
                            );
                        }
                        decoded_count += 1;
                    }
                    decode_time += decode_started.elapsed();
                }
            }
            let elapsed = started.elapsed().as_secs_f64();
            let fps = decoded_count as f64 / elapsed;
            eprintln!("4K GPU pipeline: requested_fps={requested_fps} vendor={vendor:?} codec={format:?} encoded={encoded_count} decoded={decoded_count} seconds={elapsed:.3} fps={fps:.2} bytes={bytes} target_kbps={}", encoder.bitrate());
            eprintln!(
                "GPU stage throughput: encode_fps={:.2} decode_fps={:.2} (serial, same GPU)",
                encoded_count as f64 / encode_time.as_secs_f64(),
                decoded_count as f64 / decode_time.as_secs_f64()
            );
            assert_eq!(encoded_count, frame_count);
            assert_eq!(decoded_count, frame_count);
            reached_target |= fps > minimum_fps;
        }
        assert!(
            reached_target,
            "no hardware codec completed the requested 4K validation on this host"
        );
    }
}

fn check_picture(
    decoder: &mut Decoder,
    frame: VideoFrame,
    width: u32,
    height: u32,
    bright: bool,
    pts: i64,
) {
    let frames = match frame.union.unwrap() {
        video_frame::Union::H264s(frames) | video_frame::Union::H265s(frames) => frames,
        _ => panic!("unexpected codec"),
    };
    let mut decoded = 0;
    for packet in frames.frames {
        assert_eq!(packet.pts, pts);
        for picture in decoder.decode(&packet.data).unwrap() {
            assert_eq!((picture.width, picture.height), (width as _, height as _));
            let center = (height as usize / 2) * picture.linesize[0] as usize + width as usize / 2;
            let y = picture.data[0][center];
            assert!(
                if bright { y > 160 } else { y < 90 },
                "stale or overwritten pixels: expected bright={}, got Y={}",
                bright,
                y
            );
            decoded += 1;
        }
    }
    assert!(decoded > 0, "encoder output did not decode to a picture");
}

#[test]
#[ignore = "requires hardware H.264/H.265 encoders; run explicitly on GPU hosts"]
fn hardware_repeats_own_pixels_and_reset_on_recreation() {
    unsafe {
        let mut raw_factory = ptr::null_mut();
        assert_eq!(
            CreateDXGIFactory1(&IDXGIFactory1::uuidof(), &mut raw_factory),
            0
        );
        let factory = Com(raw_factory as *mut IDXGIFactory1);
        let mut tested = 0;
        for index in 0.. {
            let mut raw_adapter = ptr::null_mut();
            let result = (*factory.0).EnumAdapters1(index, &mut raw_adapter);
            if result == DXGI_ERROR_NOT_FOUND {
                break;
            }
            assert_eq!(result, 0);
            let adapter = Com(raw_adapter);
            let mut desc = mem::zeroed();
            assert_eq!((*adapter.0).GetDesc1(&mut desc), 0);
            let vendor = match desc.VendorId {
                0x10de => Driver::NV,
                0x1002 => Driver::AMF,
                0x8086 => Driver::MFX,
                _ => continue,
            };
            let luid = ((desc.AdapterLuid.HighPart as i64) << 32) | desc.AdapterLuid.LowPart as i64;
            let mut raw_device = ptr::null_mut();
            let mut raw_context = ptr::null_mut();
            assert_eq!(
                D3D11CreateDevice(
                    adapter.0 as _,
                    D3D_DRIVER_TYPE_UNKNOWN,
                    ptr::null_mut(),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                    ptr::null(),
                    0,
                    D3D11_SDK_VERSION,
                    &mut raw_device,
                    ptr::null_mut(),
                    &mut raw_context,
                ),
                0
            );
            let device = Com(raw_device);
            let context = Com(raw_context);
            for driver in [Driver::FFMPEG, vendor.clone()] {
                for format in [DataFormat::H264, DataFormat::H265] {
                    for (width, height) in [(320, 240), (640, 360)] {
                        let ctx = EncodeContext {
                            f: FeatureContext {
                                driver: driver.clone(),
                                vendor: vendor.clone(),
                                luid,
                                data_format: format,
                            },
                            d: DynamicContext {
                                device: Some(device.0 as _),
                                width: width as _,
                                height: height as _,
                                kbitrate: 1000,
                                framerate: 30,
                                gop: MAX_GOP as _,
                            },
                        };
                        let native = match Encoder::new(ctx.clone()) {
                            Ok(encoder) => encoder,
                            Err(()) => {
                                eprintln!(
                                    "SKIP unavailable {:?} {:?} {:?} adapter={luid:#x}",
                                    vendor, driver, format
                                );
                                continue;
                            }
                        };
                        let mut encoder = VRamEncoder {
                            encoder: native,
                            format,
                            ctx,
                            bitrate: 1000,
                        };
                        assert!(encoder.encode_to_message(EncodeInput::Repeat, 0).is_err());
                        assert!(encoder
                            .encode_to_message(EncodeInput::Texture((ptr::null_mut(), 0)), 0)
                            .is_err());
                        let mut decoder = Decoder::new(DecodeContext {
                            name: if format == DataFormat::H264 {
                                "h264"
                            } else {
                                "hevc"
                            }
                            .into(),
                            device_type: AVHWDeviceType::AV_HWDEVICE_TYPE_NONE,
                            thread_count: 1,
                        })
                        .unwrap();
                        let source = texture(device.0, width, height, 32);
                        let frame = encoder
                            .encode_to_message(EncodeInput::Texture((source.0 as _, 0)), 0)
                            .unwrap();
                        check_picture(&mut decoder, frame, width, height, false, 0);

                        // Overwrite and release the capture resource before any repeats.
                        let overwritten = pixels(width, height, 224);
                        (*context.0).UpdateSubresource(
                            source.0 as _,
                            0,
                            ptr::null(),
                            overwritten.as_ptr() as _,
                            width * 4,
                            0,
                        );
                        (*context.0).Flush();
                        drop(source);
                        for count in 1..=100 {
                            let pts = count * 100;
                            let frame =
                                encoder.encode_to_message(EncodeInput::Repeat, pts).unwrap();
                            check_picture(&mut decoder, frame, width, height, false, pts);
                        }

                        let source = texture(device.0, width, height, 224);
                        let frame = encoder
                            .encode_to_message(EncodeInput::Texture((source.0 as _, 0)), 10100)
                            .unwrap();
                        check_picture(&mut decoder, frame, width, height, true, 10100);
                        drop(source);
                        encoder.encoder.set_bitrate(1500).unwrap();
                        let frame = encoder
                            .encode_to_message(EncodeInput::Repeat, 10200)
                            .unwrap();
                        check_picture(&mut decoder, frame, width, height, true, 10200);
                        eprintln!(
                            "PASS {:?} {:?} {:?} {width}x{height} adapter={luid:#x}",
                            vendor, driver, format
                        );
                        tested += 1;
                    }
                }
            }
        }
        assert!(tested > 0, "no hardware encoders were tested");
        eprintln!("Validated {tested} encoder/codec/resolution combinations");
    }
}
