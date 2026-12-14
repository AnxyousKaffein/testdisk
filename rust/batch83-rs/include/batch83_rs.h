/* C API of the Rust port of `src/file_doc.c`. */
#ifndef BATCH83_RS_H
#define BATCH83_RS_H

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

extern const file_hint_t file_hint_doc;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
typedef void (*file_rename_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_doc(void);
file_check_fn rust_anything_file_check_doc(void);
file_rename_fn rust_anything_file_rename_doc(void);
void rust_anything_register_header_check_doc(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_doc_obj;
void file_check_doc_aux(file_recovery_t *file_recovery, const uint64_t offset);

#endif /* BATCH83_RS_H */
