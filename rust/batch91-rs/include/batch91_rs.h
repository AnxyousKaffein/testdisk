/* C API of the Rust port of batch91 hints (ace/aseprite/asf). */
#ifndef BATCH91_RS_H
#define BATCH91_RS_H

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

extern const file_hint_t file_hint_ace;
extern const file_hint_t file_hint_aseprite;
extern const file_hint_t file_hint_asf;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_ace(void);
header_check_fn rust_anything_header_check_aseprite(void);
header_check_fn rust_anything_header_check_asf(void);
file_check_fn rust_anything_file_check_ace(void);
void rust_anything_register_header_check_ace(file_stat_t *f);
void rust_anything_register_header_check_aseprite(file_stat_t *f);
void rust_anything_register_header_check_asf(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_ace_obj;
extern const file_hint_t rust_anything_file_hint_aseprite_obj;
extern const file_hint_t rust_anything_file_hint_asf_obj;

#endif /* BATCH91_RS_H */
