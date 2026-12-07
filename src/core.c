#include <stdlib.h>
#include <string.h>

#include <flattree.h>

#include "hc/core.h"
#include "hc/crypto.h"
#include "hc/keys.h"

#include "array.h"
#include "core.h"
#include "db.h"
#include "merkle_tree.h"

int
hc_core_init(hc_core_t **result, uint64_t core_ptr, uint64_t data_ptr, hc__db_t *db, const hc_hash_t key, const hc_hash_t discovery_key) {
  hc_core_t *core = malloc(sizeof(hc_core_t));
  if (core == NULL) return -1;

  core->db = (hc__db_core_t){db, core_ptr, data_ptr};
  memcpy(core->key, key, sizeof(hc_hash_t));
  memcpy(core->discovery_key, discovery_key, sizeof(hc_hash_t));
  core->manifest = NULL;
  core->fork = 0;
  hc__array_init(&core->tree.roots);
  core->tree.length = 0;
  core->tree.byte_length = 0;

  *result = core;
  return 0;
}

void
hc_core_destroy(hc_core_t *core) {
  if (core->manifest) {
    hc_manifest_destroy(core->manifest);
    free(core->manifest);
  }
  hc__array_destroy(&core->tree.roots);
  free(core);
}

const uint8_t *
hc_core_key(const hc_core_t *core) {
  return core->key;
}

const uint8_t *
hc_core_discovery_key(const hc_core_t *core) {
  return core->discovery_key;
}

uint64_t
hc_core_length(const hc_core_t *core) {
  return core->tree.length;
}

uint64_t
hc_core_byte_length(const hc_core_t *core) {
  return core->tree.byte_length;
}

static void
hc_core__tree_hash(const hc_merkle_tree_t *tree, hc_hash_t result) {
  hc_crypto_tree(result, (const hc_crypto_node_t *) tree->roots.buffers, tree->roots.length);
}

void
hc_core_tree_hash(const hc_core_t *core, hc_hash_t result) {
  hc_core__tree_hash(&core->tree, result);
}

static int
hc_core_append_work(hc_core_upgrade_t *upgrade, hc__db_core_write_t *write, const hc_buf_t *buffers, size_t count) {
  // Each block is written along with its tree nodes, of which there are two
  // per block on average, followed by a single head.
  int err = hc__db_core_write_reserve(write, 3 * count + 1);
  if (err < 0) return err;

  err = hc_merkle_tree_append(&upgrade->tree, write, buffers, count);
  if (err < 0) return err;

  for (size_t i = 0; i < count; i++) {
    err = hc__db_core_write_block(write, upgrade->core->tree.length + i, buffers[i]);
    if (err < 0) return err;
  }

  hc_head_t head = {
    .fork = upgrade->core->fork,
    .length = upgrade->tree.length,
  };
  hc_core__tree_hash(&upgrade->tree, head.root_hash);

  err = hc__db_core_write_head(write, &head);
  if (err < 0) return err;

  return hc__db_core_write_flush(write);
}

int
hc_core_append(hc_core_t *core, const hc_buf_t *buffers, size_t count) {
  hc_core_upgrade_t upgrade;
  int err = hc_core_upgrade_init(&upgrade, core);
  if (err < 0) return err;

  hc__db_core_write_t *write = hc__db_core_write_init(&core->db);

  err = hc_core_append_work(&upgrade, write, buffers, count);

  if (err == 0) hc_core_commit(&upgrade);

  hc__db_core_write_destroy(write);
  hc_core_upgrade_destroy(&upgrade);
  return err;
}

int
hc_core_checkout(hc_core_t *core, uint64_t length) {
  // TODO: load roots for `length` from storage and recompute byte_length.
  core->tree.length = length;
  return 0;
}

int
hc_core_load(hc_core_t *core) {
  hc_small_key_t head_key;
  hc_key_core_head(&head_key, core->db.data_ptr);

  hc_buf_t value;
  int err = hc__db_read(core->db.db, &head_key.buf, &value, 1);
  if (err < 0) return err;

  if (value.buffer == NULL) return 0;

  // The decoded head borrows from the value, such as for the signature, so
  // the value must outlive it.
  hc_head_t head = {0};
  compact_state_t state = {0, value.len, value.buffer};
  err = hc_head_decode(&state, &head);

  if (err == 0) {
    core->fork = head.fork;
    core->tree.length = head.length;
    hc_head_destroy(&head);
  }

  hc__db_value_destroy(&value);
  if (err < 0) return err;

  hc_merkle_tree_t *tree = &core->tree;
  if (tree->length == 0) return 0;

  uint64_t root_indices[64];
  int nroots = flat_tree_full_roots(tree->length * 2, root_indices);
  if (nroots < 0) return -1;

  if (hc__array_grow(&tree->roots, (size_t) nroots) < 0) return -1;

  hc__db_core_read_t *read = hc__db_core_read_init(&core->db);

  for (int i = 0; i < nroots && err == 0; i++) {
    err = hc__db_core_read_get_tree_node(read, root_indices[i], &tree->roots.buffers[i]);
  }

  if (err == 0) err = hc__db_core_read_flush(read);

  hc__db_core_read_destroy(read);
  if (err < 0) return err;

  tree->roots.length = (size_t) nroots;

  tree->byte_length = 0;
  for (int i = 0; i < nroots; i++) {
    tree->byte_length += tree->roots.buffers[i].size;
  }

  return 0;
}

int
hc_core_upgrade_init(hc_core_upgrade_t *upgrade, hc_core_t *core) {
  hc_merkle_tree_t *tree = &upgrade->tree;

  upgrade->core = core;
  *tree = core->tree;
  hc__array_init(&tree->roots);

  if (hc__array_grow(&tree->roots, core->tree.roots.length) < 0) return -1;

  if (core->tree.roots.length > 0) {
    memcpy(tree->roots.buffers, core->tree.roots.buffers, core->tree.roots.length * sizeof(*tree->roots.buffers));
  }

  tree->roots.length = core->tree.roots.length;

  return 0;
}

void
hc_core_upgrade_destroy(hc_core_upgrade_t *upgrade) {
  hc__array_destroy(&upgrade->tree.roots);
}

void
hc_core_commit(hc_core_upgrade_t *upgrade) {
  hc_core_t *core = upgrade->core;

  hc__array_destroy(&core->tree.roots);
  core->tree = upgrade->tree;

  hc__array_init(&upgrade->tree.roots);
}
