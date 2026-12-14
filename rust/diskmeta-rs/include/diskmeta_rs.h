/* C API of the Rust port of `src/setdate.c` + `src/hidden.c` + `src/autoset.c`. */
#ifndef DISKMETA_RS_H
#define DISKMETA_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>
#include <time.h>

int set_date(const char *pathname, time_t actime, time_t modtime);
int is_hpa_or_dco(const void *disk);
void autoset_unit(void *disk);

/* The same functions under `rust_anything_` names, for shadow runs. */
int rust_anything_set_date(const char *pathname, time_t actime, time_t modtime);
int rust_anything_is_hpa_or_dco(const void *disk);
void rust_anything_autoset_unit(void *disk);

#endif /* DISKMETA_RS_H */
