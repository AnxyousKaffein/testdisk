/* C API of the Rust port of `src/file_lxo.c` + `src/file_lz.c` + `src/file_lzh.c` + `src/file_lzo.c`. */
#ifndef BATCH33_RS_H
#define BATCH33_RS_H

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

extern const file_hint_t file_hint_lxo;
extern const file_hint_t file_hint_lz;
extern const file_hint_t file_hint_lzh;
extern const file_hint_t file_hint_lzo;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_lxo(void);
header_check_fn rust_anything_header_check_lz(void);
header_check_fn rust_anything_header_check_lzh(void);
header_check_fn rust_anything_header_check_lzo(void);
file_rename_fn rust_anything_file_rename_level0(void);
void rust_anything_register_header_check_lxo(file_stat_t *f);
void rust_anything_register_header_check_lz(file_stat_t *f);
void rust_anything_register_header_check_lzh(file_stat_t *f);
void rust_anything_register_header_check_lzo(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_lxo_obj;
extern const file_hint_t rust_anything_file_hint_lz_obj;
extern const file_hint_t rust_anything_file_hint_lzh_obj;
extern const file_hint_t rust_anything_file_hint_lzo_obj;

#endif /* BATCH33_RS_H */
