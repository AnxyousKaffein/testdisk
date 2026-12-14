/* C API of the Rust port of `src/fatx.c` + `src/partgptro.c`. */
#ifndef FATX_RS_H
#define FATX_RS_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <sys/types.h>

struct disk_fatx;
struct disk_t;
struct list_part_t;
struct partition_t;

int check_FATX(struct disk_t *disk_car, struct partition_t *partition);
int recover_FATX(const struct disk_fatx *fatx_block, struct partition_t *partition);
int write_part_gpt(struct disk_t *disk_car, const struct list_part_t *list_part, int ro, int verbose);

/* The same functions under `rust_anything_` names, for shadow runs. */
int rust_anything_check_FATX(struct disk_t *disk_car, struct partition_t *partition);
int rust_anything_recover_FATX(const struct disk_fatx *fatx_block, struct partition_t *partition);
int rust_anything_write_part_gpt(struct disk_t *disk_car, const struct list_part_t *list_part, int ro, int verbose);

#endif /* FATX_RS_H */
