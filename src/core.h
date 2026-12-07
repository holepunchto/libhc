#ifndef HC_CORE_PRIVATE_H
#define HC_CORE_PRIVATE_H

#include <stdint.h>

#include <hc_schema.h>

#include "hc/core.h"
#include "hc/crypto.h"
#include "hc/manifest.h"

#include "db.h"
#include "merkle_tree.h"

struct hc_core_s {
  hc__db_core_t db;
  hc_hash_t key;
  hc_hash_t discovery_key;
  hc_manifest_t *manifest;
  uint64_t fork;
  hc_merkle_tree_t tree;
};

int
hc_core_init(hc_core_t **result, uint64_t core_ptr, uint64_t data_ptr, hc__db_t *db, const hc_hash_t key, const hc_hash_t discovery_key);

int
hc_core_load(hc_core_t *core);

typedef struct hc_core_upgrade_s hc_core_upgrade_t;

// Forks the tree of a core, so changes can be applied all at once with
// hc_core_commit or dropped with hc_core_upgrade_destroy.
struct hc_core_upgrade_s {
  hc_core_t *core;
  hc_merkle_tree_t tree;
};

int
hc_core_upgrade_init(hc_core_upgrade_t *upgrade, hc_core_t *core);

void
hc_core_upgrade_destroy(hc_core_upgrade_t *upgrade);

void
hc_core_commit(hc_core_upgrade_t *upgrade);

#endif // HC_CORE_PRIVATE_H
