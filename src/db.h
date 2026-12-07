#ifndef HC_DB_PRIVATE_H
#define HC_DB_PRIVATE_H

#include <stddef.h>
#include <stdint.h>

#include <hc_schema.h>
#include <rocksdb.h>
#include <uv.h>

#include "hc/buffer.h"
#include "hc/crypto.h"

// Bundle of a rocksdb handle and the active column family. Owned by an
// hc_store_t; borrowed (by pointer) by per-core db handles. The store
// only ever talks to one (rocks, cf) combo, so they travel together.
typedef struct hc__db_s hc__db_t;

struct hc__db_s {
  rocksdb_t rocks;
  rocksdb_column_family_t *cf;
};

typedef struct hc__db_core_s hc__db_core_t;

struct hc__db_core_s {
  hc__db_t *db;
  uint64_t core_ptr;
  uint64_t data_ptr;
};

typedef struct hc_store_core_lookup_s {
  uint8_t found;
  hc_store_core_t record;
} hc_store_core_lookup_t;

// Opens the rocksdb at `path` synchronously and stashes a handle to the
// `corestore` column family - same name and tuning as the JS
// hypercore-storage uses, so on-disk layout is interoperable.
int
hc__db_init(hc__db_t *db, const char *path, uv_loop_t *loop);

void
hc__db_destroy(hc__db_t *db);

typedef struct {
  hc_buf_t key;
  hc_buf_t value;
} hc__db_put_t;

int
hc__db_write(hc__db_t *db, const hc__db_put_t *puts, size_t len);

// Fills `values` with the value of each key, or an empty buffer if the key
// is missing. Release each non-empty value with hc__db_value_destroy.
int
hc__db_read(hc__db_t *db, const hc_buf_t *keys, hc_buf_t *values, size_t len);

void
hc__db_value_destroy(hc_buf_t *value);

typedef struct hc__db_core_write_s hc__db_core_write_t;

hc__db_core_write_t *
hc__db_core_write_init(hc__db_core_t *db);

void
hc__db_core_write_destroy(hc__db_core_write_t *write);

int
hc__db_core_write_reserve(hc__db_core_write_t *write, size_t additional);

int
hc__db_core_write_head(hc__db_core_write_t *write, const hc_head_t *head);

// The bytes referenced by `value` must remain valid until hc__db_core_write_flush.
int
hc__db_core_write_block(hc__db_core_write_t *write, uint64_t index, hc_buf_t value);

int
hc__db_core_write_flush(hc__db_core_write_t *write);

typedef struct hc__db_core_read_s hc__db_core_read_t;

hc__db_core_read_t *
hc__db_core_read_init(hc__db_core_t *db);

void
hc__db_core_read_destroy(hc__db_core_read_t *read);

int
hc__db_core_read_get_tree_node(hc__db_core_read_t *read, uint64_t index, hc_tree_node_t *result);

int
hc__db_core_read_flush(hc__db_core_read_t *read);

typedef struct hc__db_store_write_s hc__db_store_write_t;

hc__db_store_write_t *
hc__db_store_write_init(hc__db_t *db);

void
hc__db_store_write_destroy(hc__db_store_write_t *write);

int
hc__db_store_write_set_head(hc__db_store_write_t *write, const hc_store_head_t *head);

int
hc__db_store_write_put_core(hc__db_store_write_t *write, const hc_hash_t discovery_key, uint64_t core_ptr, uint64_t data_ptr);

int
hc__db_store_write_flush(hc__db_store_write_t *write);

typedef struct hc__db_store_read_s hc__db_store_read_t;

hc__db_store_read_t *
hc__db_store_read_init(hc__db_t *db);

void
hc__db_store_read_destroy(hc__db_store_read_t *read);

// Leaves `result` untouched if the store has no head yet.
int
hc__db_store_read_get_head(hc__db_store_read_t *read, hc_store_head_t *result);

// Sets result.found to 0 on miss, or to 1 on hit along with result.record.
int
hc__db_store_read_get_core(hc__db_store_read_t *read, const hc_hash_t discovery_key, hc_store_core_lookup_t *result);

int
hc__db_store_read_flush(hc__db_store_read_t *read);

#endif // HC_DB_PRIVATE_H
