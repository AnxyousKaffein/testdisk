/* C API of the Rust port of `src/file_fos.c` + `src/file_found.c` + `src/file_freeway.c` + `src/file_fwd.c`. */
#ifndef BATCH23_RS_H
#define BATCH23_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct file_hint_struct;
struct file_stat_struct;
struct file_recovery_struct;
struct alloc_data_struct;
typedef struct file_hint_struct file_hint_t;
typedef struct file_stat_struct file_stat_t;
typedef struct file_recovery_struct file_recovery_t;
typedef struct alloc_data_struct alloc_data_t;

extern const file_hint_t file_hint_fos;
extern const file_hint_t file_hint_freeway;
extern const file_hint_t file_hint_fwd;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
header_check_fn rust_anything_header_check_fos(void);
header_check_fn rust_anything_header_check_freeway(void);
header_check_fn rust_anything_header_check_fwd(void);
void rust_anything_register_header_check_fos(file_stat_t *f);
void rust_anything_register_header_check_freeway(file_stat_t *f);
void rust_anything_register_header_check_fwd(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_fos_obj;
extern const file_hint_t rust_anything_file_hint_freeway_obj;
extern const file_hint_t rust_anything_file_hint_fwd_obj;

/* src/file_found.c */
alloc_data_t *file_found(alloc_data_t *current_search_space, const uint64_t offset, file_stat_t *file_stat);
alloc_data_t *rust_anything_file_found(alloc_data_t *current_search_space, const uint64_t offset, file_stat_t *file_stat);

#endif /* BATCH23_RS_H */
