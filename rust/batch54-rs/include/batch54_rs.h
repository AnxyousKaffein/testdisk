/* C API of the Rust port of `src/file_rx2.c` + `src/file_save.c` + `src/file_sdsk.c` + `src/file_sdw.c`. */
#ifndef BATCH54_RS_H
#define BATCH54_RS_H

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

extern const file_hint_t file_hint_rx2;
extern const file_hint_t file_hint_save;
extern const file_hint_t file_hint_sdsk;
extern const file_hint_t file_hint_sdw;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_rx2(void);
header_check_fn rust_anything_header_check_save(void);
header_check_fn rust_anything_header_check_sdsk(void);
header_check_fn rust_anything_header_check_sdw(void);
void rust_anything_register_header_check_rx2(file_stat_t *f);
void rust_anything_register_header_check_save(file_stat_t *f);
void rust_anything_register_header_check_sdsk(file_stat_t *f);
void rust_anything_register_header_check_sdw(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_rx2_obj;
extern const file_hint_t rust_anything_file_hint_save_obj;
extern const file_hint_t rust_anything_file_hint_sdsk_obj;
extern const file_hint_t rust_anything_file_hint_sdw_obj;

#endif /* BATCH54_RS_H */
