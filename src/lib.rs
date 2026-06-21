#![allow(non_camel_case_types)]

use std::ffi::c_void;
use cros_codecs::c2_wrapper::{C2Wrapper, C2DecodeJob, C2EncodeJob, DrainMode};
use cros_codecs::c2_wrapper::c2_decoder::C2DecoderWorker;
use cros_codecs::c2_wrapper::c2_vaapi_decoder::{C2VaapiDecoder, C2VaapiDecoderOptions};
use cros_codecs::c2_wrapper::c2_encoder::C2EncoderWorker;
use cros_codecs::c2_wrapper::c2_vaapi_encoder::{C2VaapiEncoder, C2VaapiEncoderOptions};
use cros_codecs::encoder::{EncoderProfile, EncoderLevel};
use cros_codecs::video_frame::generic_dma_video_frame::GenericDmaVideoFrame;
use cros_codecs::Fourcc;
use cros_codecs::Resolution;

pub type VaapiC2DecoderType = C2Wrapper<C2DecodeJob<GenericDmaVideoFrame<()>>, C2DecoderWorker<GenericDmaVideoFrame<()>, C2VaapiDecoder>>;
pub type VaapiC2EncoderType = C2Wrapper<C2EncodeJob<GenericDmaVideoFrame<()>>, C2EncoderWorker<GenericDmaVideoFrame<()>, C2VaapiEncoder>>;
pub type FFI_C2DecodeJob = C2DecodeJob<GenericDmaVideoFrame<()>>;
pub type FFI_C2EncodeJob = C2EncodeJob<GenericDmaVideoFrame<()>>;
pub type FFI_VideoFrame = GenericDmaVideoFrame<()>;

#[repr(C)]
pub struct VaapiC2Decoder { _data: [u8; 0] }
#[repr(C)]
pub struct VaapiC2Encoder { _data: [u8; 0] }
#[repr(C)]
pub struct C2DecodeJobOpaque { _data: [u8; 0] }
#[repr(C)]
pub struct C2EncodeJobOpaque { _data: [u8; 0] }
#[repr(C)]
pub struct FFI_VideoFrameOpaque { _data: [u8; 0] }

#[repr(C)]
pub struct FFI_StreamInfo {
    pub format: u32,
    pub min_num_frames: usize,
    pub coded_width: u32,
    pub coded_height: u32,
    pub display_width: u32,
    pub display_height: u32,
}

// Callbacks
pub type ErrorCallback = extern "C" fn(*mut c_void, i32);
pub type WorkDoneCallback = extern "C" fn(*mut c_void, *mut C2DecodeJobOpaque);
pub type FramepoolHintCallback = extern "C" fn(*mut c_void, FFI_StreamInfo, *mut bool, *mut bool);
pub type AllocCallback = extern "C" fn(*mut c_void) -> *mut FFI_VideoFrameOpaque;

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_decoder_new(
    input_fourcc: u32,
    output_fourcc: u32,
    user_data: *mut c_void,
    error_cb: ErrorCallback,
    work_done_cb: WorkDoneCallback,
    framepool_hint_cb: FramepoolHintCallback,
    alloc_cb: AllocCallback,
) -> *mut VaapiC2Decoder {
    let user_data_error = user_data as usize;
    let user_data_work = user_data as usize;
    let user_data_framepool = user_data as usize;
    let user_data_alloc = user_data as usize;

    let options = C2VaapiDecoderOptions {
        libva_device_path: None,
        secure: false,
    };

    let wrapper = VaapiC2DecoderType::new(
        Fourcc::from(input_fourcc),
        Fourcc::from(output_fourcc),
        move |status| {
            error_cb(user_data_error as *mut c_void, status as i32);
        },
        move |job| {
            // Need to box the job so C++ can take ownership
            let ptr = Box::into_raw(Box::new(job)) as *mut C2DecodeJobOpaque;
            work_done_cb(user_data_work as *mut c_void, ptr);
        },
        move |info| {
            let ffi_info = FFI_StreamInfo {
                format: u32::from(Fourcc::from(info.format)),
                min_num_frames: info.min_num_frames,
                coded_width: info.coded_resolution.width,
                coded_height: info.coded_resolution.height,
                display_width: info.display_rect.width,
                display_height: info.display_rect.height,
            };
            let mut linear = false;
            let mut subsample = false;
            framepool_hint_cb(user_data_framepool as *mut c_void, ffi_info, &mut linear, &mut subsample);
            (linear, subsample)
        },
        move || {
            let ptr = alloc_cb(user_data_alloc as *mut c_void) as *mut FFI_VideoFrame;
            if ptr.is_null() {
                None
            } else {
                unsafe { Some(*Box::from_raw(ptr)) }
            }
        },
        options,
    );

    Box::into_raw(Box::new(wrapper)) as *mut VaapiC2Decoder
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_decoder_free(decoder: *mut VaapiC2Decoder) {
    if !decoder.is_null() {
        unsafe {
            let _ = Box::from_raw(decoder as *mut VaapiC2DecoderType);
        }
    }
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_decoder_start(decoder: *mut VaapiC2Decoder) -> i32 {
    let dec = unsafe { &mut *(decoder as *mut VaapiC2DecoderType) };
    dec.start() as i32
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_decoder_stop(decoder: *mut VaapiC2Decoder) -> i32 {
    let dec = unsafe { &mut *(decoder as *mut VaapiC2DecoderType) };
    dec.stop() as i32
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_decoder_reset(decoder: *mut VaapiC2Decoder) -> i32 {
    let dec = unsafe { &mut *(decoder as *mut VaapiC2DecoderType) };
    dec.reset() as i32
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_decoder_drain(decoder: *mut VaapiC2Decoder, drain_mode: i32) -> i32 {
    let dec = unsafe { &mut *(decoder as *mut VaapiC2DecoderType) };
    let mode = match drain_mode {
        0 => DrainMode::EOSDrain,
        1 => DrainMode::NoEOSDrain,
        2 => DrainMode::SyntheticDrain,
        _ => DrainMode::NoDrain,
    };
    dec.drain(mode) as i32
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_decoder_queue(decoder: *mut VaapiC2Decoder, job: *mut C2DecodeJobOpaque) -> i32 {
    let dec = unsafe { &mut *(decoder as *mut VaapiC2DecoderType) };
    let job_val = unsafe { *Box::from_raw(job as *mut FFI_C2DecodeJob) };
    dec.queue(vec![job_val]) as i32
}

// Encoder FFI Callbacks
pub type EncWorkDoneCallback = extern "C" fn(*mut c_void, *mut C2EncodeJobOpaque);

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_encoder_new(
    input_fourcc: u32,
    output_fourcc: u32,
    visible_width: u32,
    visible_height: u32,
    user_data: *mut c_void,
    error_cb: ErrorCallback,
    work_done_cb: EncWorkDoneCallback,
    framepool_hint_cb: FramepoolHintCallback,
    alloc_cb: AllocCallback,
) -> *mut VaapiC2Encoder {
    let user_data_error = user_data as usize;
    let user_data_work = user_data as usize;
    let user_data_framepool = user_data as usize;
    let user_data_alloc = user_data as usize;

    let options = C2VaapiEncoderOptions {
        visible_resolution: Resolution {
            width: visible_width,
            height: visible_height,
        },
        sync_frame_period_in_num_frames: 30, // Default to 30
        profile: EncoderProfile::Unknown,
        level: EncoderLevel::Unknown,
    };

    let wrapper = VaapiC2EncoderType::new(
        Fourcc::from(input_fourcc),
        Fourcc::from(output_fourcc),
        move |status| {
            error_cb(user_data_error as *mut c_void, status as i32);
        },
        move |job| {
            let ptr = Box::into_raw(Box::new(job)) as *mut C2EncodeJobOpaque;
            work_done_cb(user_data_work as *mut c_void, ptr);
        },
        move |info| {
            let ffi_info = FFI_StreamInfo {
                format: u32::from(Fourcc::from(info.format)),
                min_num_frames: info.min_num_frames,
                coded_width: info.coded_resolution.width,
                coded_height: info.coded_resolution.height,
                display_width: info.display_rect.width,
                display_height: info.display_rect.height,
            };
            let mut linear = false;
            let mut subsample = false;
            framepool_hint_cb(user_data_framepool as *mut c_void, ffi_info, &mut linear, &mut subsample);
            (linear, subsample)
        },
        move || {
            let ptr = alloc_cb(user_data_alloc as *mut c_void) as *mut FFI_VideoFrame;
            if ptr.is_null() {
                None
            } else {
                unsafe { Some(*Box::from_raw(ptr)) }
            }
        },
        options,
    );

    Box::into_raw(Box::new(wrapper)) as *mut VaapiC2Encoder
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_encoder_free(encoder: *mut VaapiC2Encoder) {
    if !encoder.is_null() {
        unsafe {
            let _ = Box::from_raw(encoder as *mut VaapiC2EncoderType);
        }
    }
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_encoder_start(encoder: *mut VaapiC2Encoder) -> i32 {
    let enc = unsafe { &mut *(encoder as *mut VaapiC2EncoderType) };
    enc.start() as i32
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_encoder_stop(encoder: *mut VaapiC2Encoder) -> i32 {
    let enc = unsafe { &mut *(encoder as *mut VaapiC2EncoderType) };
    enc.stop() as i32
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_encoder_reset(encoder: *mut VaapiC2Encoder) -> i32 {
    let enc = unsafe { &mut *(encoder as *mut VaapiC2EncoderType) };
    enc.reset() as i32
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_encoder_drain(encoder: *mut VaapiC2Encoder, drain_mode: i32) -> i32 {
    let enc = unsafe { &mut *(encoder as *mut VaapiC2EncoderType) };
    let mode = match drain_mode {
        0 => DrainMode::EOSDrain,
        1 => DrainMode::NoEOSDrain,
        2 => DrainMode::SyntheticDrain,
        _ => DrainMode::NoDrain,
    };
    enc.drain(mode) as i32
}

#[no_mangle]
pub extern "C" fn cros_codecs_vaapi_encoder_queue(encoder: *mut VaapiC2Encoder, job: *mut C2EncodeJobOpaque) -> i32 {
    let enc = unsafe { &mut *(encoder as *mut VaapiC2EncoderType) };
    let job_val = unsafe { *Box::from_raw(job as *mut FFI_C2EncodeJob) };
    enc.queue(vec![job_val]) as i32
}

// C2EncodeJob FFI
#[no_mangle]
pub extern "C" fn cros_codecs_c2_encode_job_new() -> *mut C2EncodeJobOpaque {
    Box::into_raw(Box::new(FFI_C2EncodeJob::default())) as *mut C2EncodeJobOpaque
}

#[no_mangle]
pub extern "C" fn cros_codecs_c2_encode_job_free(job: *mut C2EncodeJobOpaque) {
    if !job.is_null() {
        unsafe {
            let _ = Box::from_raw(job as *mut FFI_C2EncodeJob);
        }
    }
}

#[no_mangle]
pub extern "C" fn cros_codecs_c2_decode_job_new() -> *mut C2DecodeJobOpaque {
    Box::into_raw(Box::new(FFI_C2DecodeJob::default())) as *mut C2DecodeJobOpaque
}

#[no_mangle]
pub extern "C" fn cros_codecs_c2_decode_job_free(job: *mut C2DecodeJobOpaque) {
    if !job.is_null() {
        unsafe {
            let _ = Box::from_raw(job as *mut FFI_C2DecodeJob);
        }
    }
}
