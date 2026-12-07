#ifndef HC_MERKLE_TREE_H
#define HC_MERKLE_TREE_H

#include <stddef.h>
#include <stdint.h>

#include <hc_schema.h>

#include "hc/buffer.h"

#include "array.h"
#include "db.h"

typedef struct {
  HC__ARRAY(hc_tree_node_t)
  roots;
  uint64_t length;
  uint64_t byte_length;
} hc_merkle_tree_t;

// Appends `count` leaves and writes the new tree nodes to `write`.
int
hc_merkle_tree_append(hc_merkle_tree_t *tree, hc__db_core_write_t *write, const hc_buf_t *buffers, size_t count);

#endif // HC_MERKLE_TREE_H
