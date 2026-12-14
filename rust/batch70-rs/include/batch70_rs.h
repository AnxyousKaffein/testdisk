/* C API of the Rust port of `src/file_xml.c` + `src/file_xpt.c` + `src/file_xsv.c` + `src/file_xv.c`. */
#ifndef BATCH70_RS_H
#define BATCH70_RS_H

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

extern const file_hint_t file_hint_xml;
extern const file_hint_t file_hint_xpt;
extern const file_hint_t file_hint_xsv;
extern const file_hint_t file_hint_xv;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_xml(void);
header_check_fn rust_anything_header_check_xpt(void);
header_check_fn rust_anything_header_check_xsv(void);
header_check_fn rust_anything_header_check_xv(void);
file_check_fn rust_anything_file_rename_xml(void);
void rust_anything_register_header_check_xml(file_stat_t *f);
void rust_anything_register_header_check_xpt(file_stat_t *f);
void rust_anything_register_header_check_xsv(file_stat_t *f);
void rust_anything_register_header_check_xv(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_xml_obj;
extern const file_hint_t rust_anything_file_hint_xpt_obj;
extern const file_hint_t rust_anything_file_hint_xsv_obj;
extern const file_hint_t rust_anything_file_hint_xv_obj;

#endif /* BATCH70_RS_H */
