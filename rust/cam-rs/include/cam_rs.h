/* C API of the Rust port of `src/file_cam.c` + `src/file_cm.c` + `src/file_binvox.c`. */
#ifndef CAM_RS_H
#define CAM_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct file_hint_struct;
struct file_stat_struct;
struct file_recovery_struct;
typedef struct file_hint_struct file_hint_t;
typedef struct file_stat_struct file_stat_t;
typedef struct file_recovery_struct file_recovery_t;

extern const file_hint_t file_hint_cam;
extern const file_hint_t file_hint_cm;
extern const file_hint_t file_hint_binvox;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_cam(void);
header_check_fn rust_anything_header_check_cm(void);
header_check_fn rust_anything_header_check_binvox(void);
void rust_anything_register_header_check_cam(file_stat_t *f);
void rust_anything_register_header_check_cm(file_stat_t *f);
void rust_anything_register_header_check_binvox(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_cam_obj;
extern const file_hint_t rust_anything_file_hint_cm_obj;
extern const file_hint_t rust_anything_file_hint_binvox_obj;

#endif /* CAM_RS_H */
