/* C API of the Rust port of `src/file_tib.c` + `src/file_tiff.c`. */
#ifndef BATCH73_RS_H
#define BATCH73_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>
#include <time.h>

struct file_hint_struct;
struct file_stat_struct;
struct file_recovery_struct;
typedef struct file_hint_struct file_hint_t;
typedef struct file_stat_struct file_stat_t;
typedef struct file_recovery_struct file_recovery_t;

extern const file_hint_t file_hint_tib;
extern const file_hint_t file_hint_tiff;

/* Shadow/harness helpers (the C ones are static). */
typedef int (*header_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int safe_header_only, const file_recovery_t *file_recovery,
    file_recovery_t *file_recovery_new);
typedef int (*data_check_fn)(const unsigned char *buffer, const unsigned int buffer_size,
    file_recovery_t *file_recovery);
typedef void (*file_check_fn)(file_recovery_t *file_recovery);
header_check_fn rust_anything_header_check_tib(void);
header_check_fn rust_anything_header_check_tib2(void);
data_check_fn rust_anything_data_check_tib2(void);
file_check_fn rust_anything_file_check_tib2(void);
void rust_anything_register_header_check_tib(file_stat_t *f);
void rust_anything_register_header_check_tiff(file_stat_t *f);
extern const file_hint_t rust_anything_file_hint_tib_obj;
extern const file_hint_t rust_anything_file_hint_tiff_obj;
/* Exported as in the C (file_tiff.c). */
unsigned int tiff_type2size(unsigned int type);
unsigned int find_tag_from_tiff_header(const unsigned char *buffer, const unsigned int buffer_size,
    const unsigned int tag, const unsigned char **potential_error);
time_t get_date_from_tiff_header(const unsigned char *buffer, const unsigned int buffer_size);

#endif /* BATCH73_RS_H */
