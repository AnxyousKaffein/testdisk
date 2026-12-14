/* C API of the Rust port of `src/suspend_no.c` + `src/tbanner.c` + `src/pbanner.c`. */
#ifndef BANNER_RS_H
#define BANNER_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct jpeg_common_struct;
typedef struct jpeg_common_struct *j_common_ptr;
struct WINDOW;
typedef struct WINDOW WINDOW;

void suspend_memory(j_common_ptr cinfo);
int resume_memory(j_common_ptr cinfo);
void aff_copy(WINDOW *window);
void aff_copy_short(WINDOW *window);

/* The same functions under `rust_anything_` names, for shadow runs. */
void rust_anything_suspend_memory(j_common_ptr cinfo);
int rust_anything_resume_memory(j_common_ptr cinfo);
void rust_anything_aff_copy(WINDOW *window);
void rust_anything_aff_copy_short(WINDOW *window);

#endif /* BANNER_RS_H */
