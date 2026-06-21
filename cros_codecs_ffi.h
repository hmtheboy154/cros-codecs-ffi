#ifndef CROS_CODECS_FFI_H
#define CROS_CODECS_FFI_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

typedef struct VaapiC2Decoder {
  uint8_t _data[0];
} VaapiC2Decoder;

typedef void (*ErrorCallback)(void*, int32_t);

typedef struct C2DecodeJobOpaque {
  uint8_t _data[0];
} C2DecodeJobOpaque;

typedef void (*WorkDoneCallback)(void*, struct C2DecodeJobOpaque*);

typedef struct FFI_StreamInfo {
  uint32_t format;
  uintptr_t min_num_frames;
  uint32_t coded_width;
  uint32_t coded_height;
  uint32_t display_width;
  uint32_t display_height;
} FFI_StreamInfo;

typedef void (*FramepoolHintCallback)(void*, struct FFI_StreamInfo, bool*, bool*);

typedef struct FFI_VideoFrameOpaque {
  uint8_t _data[0];
} FFI_VideoFrameOpaque;

typedef struct FFI_VideoFrameOpaque *(*AllocCallback)(void*);

typedef struct VaapiC2Encoder {
  uint8_t _data[0];
} VaapiC2Encoder;

typedef struct C2EncodeJobOpaque {
  uint8_t _data[0];
} C2EncodeJobOpaque;

typedef void (*EncWorkDoneCallback)(void*, struct C2EncodeJobOpaque*);

struct VaapiC2Decoder *cros_codecs_vaapi_decoder_new(uint32_t input_fourcc,
                                                     uint32_t output_fourcc,
                                                     void *user_data,
                                                     ErrorCallback error_cb,
                                                     WorkDoneCallback work_done_cb,
                                                     FramepoolHintCallback framepool_hint_cb,
                                                     AllocCallback alloc_cb);

void cros_codecs_vaapi_decoder_free(struct VaapiC2Decoder *decoder);

int32_t cros_codecs_vaapi_decoder_start(struct VaapiC2Decoder *decoder);

int32_t cros_codecs_vaapi_decoder_stop(struct VaapiC2Decoder *decoder);

int32_t cros_codecs_vaapi_decoder_reset(struct VaapiC2Decoder *decoder);

int32_t cros_codecs_vaapi_decoder_drain(struct VaapiC2Decoder *decoder, int32_t drain_mode);

int32_t cros_codecs_vaapi_decoder_queue(struct VaapiC2Decoder *decoder,
                                        struct C2DecodeJobOpaque *job);

struct VaapiC2Encoder *cros_codecs_vaapi_encoder_new(uint32_t input_fourcc,
                                                     uint32_t output_fourcc,
                                                     uint32_t visible_width,
                                                     uint32_t visible_height,
                                                     void *user_data,
                                                     ErrorCallback error_cb,
                                                     EncWorkDoneCallback work_done_cb,
                                                     FramepoolHintCallback framepool_hint_cb,
                                                     AllocCallback alloc_cb);

void cros_codecs_vaapi_encoder_free(struct VaapiC2Encoder *encoder);

int32_t cros_codecs_vaapi_encoder_start(struct VaapiC2Encoder *encoder);

int32_t cros_codecs_vaapi_encoder_stop(struct VaapiC2Encoder *encoder);

int32_t cros_codecs_vaapi_encoder_reset(struct VaapiC2Encoder *encoder);

int32_t cros_codecs_vaapi_encoder_drain(struct VaapiC2Encoder *encoder, int32_t drain_mode);

int32_t cros_codecs_vaapi_encoder_queue(struct VaapiC2Encoder *encoder,
                                        struct C2EncodeJobOpaque *job);

struct C2EncodeJobOpaque *cros_codecs_c2_encode_job_new(void);

void cros_codecs_c2_encode_job_free(struct C2EncodeJobOpaque *job);

struct C2DecodeJobOpaque *cros_codecs_c2_decode_job_new(void);

void cros_codecs_c2_decode_job_free(struct C2DecodeJobOpaque *job);

#endif  /* CROS_CODECS_FFI_H */
