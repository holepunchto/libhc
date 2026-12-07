#include <stdlib.h>
#include <string.h>

#include <hc_schema.h>

#include "hc/core.h"
#include "hc/store.h"

#include "core.h"
#include "db.h"

struct hc_store_s {
  hc__db_t db;
  hc_store_head_t head;
};

int
hc_store_init(hc_store_t **result, const char *path, uv_loop_t *loop) {
  hc_store_t *store = malloc(sizeof(hc_store_t));
  if (store == NULL) return -1;

  int err = hc__db_init(&store->db, path, loop);
  if (err < 0) {
    free(store);
    return err;
  }

  memset(&store->head, 0, sizeof(store->head));

  hc__db_store_read_t *read = hc__db_store_read_init(&store->db);

  err = hc__db_store_read_get_head(read, &store->head);
  if (err == 0) err = hc__db_store_read_flush(read);

  hc__db_store_read_destroy(read);

  if (err < 0) {
    hc_store_destroy(store);
    return err;
  }

  *result = store;
  return 0;
}

void
hc_store_destroy(hc_store_t *store) {
  hc__db_destroy(&store->db);
  free(store);
}

int
hc_store_create(hc_store_t *store, hc_core_t **result, const hc_hash_t key, const hc_hash_t discovery_key) {
  uint64_t core_ptr = store->head.cores;
  uint64_t data_ptr = store->head.datas;
  store->head.cores++;
  store->head.datas++;

  hc__db_store_write_t *write = hc__db_store_write_init(&store->db);

  int err = hc__db_store_write_set_head(write, &store->head);
  if (err == 0) err = hc__db_store_write_put_core(write, discovery_key, core_ptr, data_ptr);
  if (err == 0) err = hc__db_store_write_flush(write);

  hc__db_store_write_destroy(write);

  if (err < 0) {
    store->head.cores--;
    store->head.datas--;
    return err;
  }

  return hc_core_init(result, core_ptr, data_ptr, &store->db, key, discovery_key);
}

int
hc_store_get(hc_store_t *store, hc_core_t **result, const hc_hash_t key, const hc_hash_t discovery_key) {
  hc_store_core_lookup_t entry;

  hc__db_store_read_t *read = hc__db_store_read_init(&store->db);

  int err = hc__db_store_read_get_core(read, discovery_key, &entry);
  if (err == 0) err = hc__db_store_read_flush(read);

  hc__db_store_read_destroy(read);
  if (err < 0) return err;

  if (!entry.found) return -1;

  hc_core_t *core;
  err = hc_core_init(&core, entry.record.core_ptr, entry.record.data_ptr, &store->db, key, discovery_key);
  if (err < 0) return err;

  err = hc_core_load(core);
  if (err < 0) {
    hc_core_destroy(core);
    return err;
  }

  *result = core;
  return 0;
}
