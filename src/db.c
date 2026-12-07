#include <stdlib.h>

#include <rocksdb.h>
#include <uv.h>

#include "db.h"

int
hc__db_init(hc__db_t *db, const char *path, uv_loop_t *loop) {
  if (path == NULL) return -1;

  rocksdb_options_t opts;
  rocksdb_options_init(&opts);
  opts.create_if_missing = true;
  opts.create_missing_column_families = true;

  // Mirror hypercore-storage/lib/index.js createColumnFamily: blob files
  // for large values, 8KB table blocks, index/filter blocks cached.
  rocksdb_column_family_options_t cf_opts;
  rocksdb_column_family_options_init(&cf_opts);
  cf_opts.compaction_style = rocksdb_level_compaction;
  cf_opts.enable_blob_files = true;
  cf_opts.min_blob_size = 4096;
  cf_opts.blob_file_size = 256ULL * 1024 * 1024;
  cf_opts.enable_blob_garbage_collection = true;
  cf_opts.block_size = 8 * 1024;
  cf_opts.cache_index_and_filter_blocks = true;
  cf_opts.format_version = 6;

  rocksdb_column_family_descriptor_t descs[2] = {
    rocksdb_column_family_descriptor("default", NULL),
    rocksdb_column_family_descriptor("corestore", &cf_opts),
  };
  rocksdb_column_family_t *handles[2] = {NULL, NULL};

  rocksdb_open_t req;
  int rc = rocksdb_open(loop, &db->rocks, &req, path, &opts, descs, handles, 2, NULL, NULL);
  int err = (rc < 0 || req.error != NULL) ? -1 : 0;
  rocksdb_open_cleanup(&req);
  if (err < 0) return err;

  // We only operate on the corestore CF. The default CF must be opened
  // (rocksdb requires every existing CF to appear in the descriptor
  // list), but we don't use it, so destroy the handle right away.
  // rocksdb_column_family_destroy frees the handle, not the data.
  rocksdb_column_family_destroy(&db->rocks, handles[0]);
  db->cf = handles[1];

  return 0;
}

void
hc__db_destroy(hc__db_t *db) {
  rocksdb_column_family_destroy(&db->rocks, db->cf);

  rocksdb_close_t req;
  rocksdb_close(&db->rocks, &req, NULL, NULL);
  rocksdb_close_cleanup(&req);
}

static rocksdb_slice_t
hc__db_slice(hc_buf_t buf) {
  return rocksdb_slice_init((const char *) buf.buffer, buf.len);
}

int
hc__db_write(hc__db_t *db, const hc__db_put_t *puts, size_t len) {
  if (len == 0) return 0;

  rocksdb_write_t *writes = malloc(len * sizeof(rocksdb_write_t));
  if (writes == NULL) return -1;

  for (size_t i = 0; i < len; i++) {
    writes[i].type = rocksdb_put;
    writes[i].column_family = db->cf;
    writes[i].key = hc__db_slice(puts[i].key);
    writes[i].value = hc__db_slice(puts[i].value);
  }

  rocksdb_write_batch_t batch;
  int rc = rocksdb_write(&db->rocks, &batch, writes, len, NULL, NULL);
  int err = (rc < 0 || batch.error != NULL) ? -1 : 0;
  rocksdb_write_cleanup(&batch);
  free(writes);
  return err;
}

int
hc__db_read(hc__db_t *db, const hc_buf_t *keys, hc_buf_t *values, size_t len) {
  if (len == 0) return 0;

  rocksdb_read_t *reads = malloc(len * sizeof(rocksdb_read_t));
  if (reads == NULL) return -1;

  for (size_t i = 0; i < len; i++) {
    reads[i].type = rocksdb_get;
    reads[i].column_family = db->cf;
    reads[i].key = hc__db_slice(keys[i]);
    reads[i].value = rocksdb_slice_empty();
  }

  rocksdb_read_batch_t batch;
  int rc = rocksdb_read(&db->rocks, &batch, reads, len, NULL, NULL);
  int err = rc < 0 ? -1 : 0;

  for (size_t i = 0; i < len && err == 0; i++) {
    if (batch.errors != NULL && batch.errors[i] != NULL) err = -1;
  }

  for (size_t i = 0; i < len; i++) {
    if (err < 0 && reads[i].value.data != NULL) {
      rocksdb_slice_destroy(&reads[i].value);
      reads[i].value = rocksdb_slice_empty();
    }

    values[i].buffer = (uint8_t *) (uintptr_t) reads[i].value.data;
    values[i].len = reads[i].value.len;
  }

  rocksdb_read_cleanup(&batch);
  free(reads);
  return err;
}

// The value is allocated by librocksdb, which on Windows may use a heap of its
// own, so it must also be freed by librocksdb.
void
hc__db_value_destroy(hc_buf_t *value) {
  rocksdb_slice_t slice = hc__db_slice(*value);
  rocksdb_slice_destroy(&slice);
}
