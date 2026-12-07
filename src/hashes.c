#include <stdlib.h>
#include <string.h>

#include <compact.h>
#include <sodium.h>

#include "hc/hashes.h"

int
hc_manifest_init_single_signer(hc_manifest_t *manifest, const hc_crypto_keypair_t *keypair) {
  manifest->signers = malloc(sizeof(hc_signer_t));
  if (manifest->signers == NULL) return -1;
  manifest->signers_len = 1;

  hc_signer_t *signer = &manifest->signers[0];
  signer->signature = HC_SIGNATURE_FUNC_ED25519;
  memcpy(signer->namespace, hc_hashes()->default_namespace, sizeof(hc_hash_t));
  memcpy(signer->public_key, keypair->public_key, HC_CRYPTO_KEY_SIZE);

  manifest->version = 1;
  manifest->hash = HC_HASH_FUNC_BLAKE2B;
  manifest->allow_patch = false;
  manifest->quorum = 1;
  manifest->has_prologue = false;
  manifest->has_linked = false;
  manifest->linked = NULL;
  manifest->linked_len = 0;
  manifest->has_user_data = false;
  manifest->user_data = NULL;
  manifest->user_data_len = 0;

  return 0;
}

int
hc_hashes_manifest(hc_hash_t out, const hc_manifest_t *manifest) {
  compact_state_t state = {0, 0, NULL};
  if (hc_manifest_preencode(&state, manifest) < 0) return -1;

  uint8_t *buf = malloc(state.end);
  if (buf == NULL) return -1;

  state = (compact_state_t){0, state.end, buf};
  if (hc_manifest_encode(&state, manifest) < 0) {
    free(buf);
    return -1;
  }

  crypto_generichash_state hash_state;
  crypto_generichash_init(&hash_state, NULL, 0, HC_CRYPTO_HASH_SIZE);
  crypto_generichash_update(&hash_state, hc_hashes()->manifest, HC_CRYPTO_HASH_SIZE);
  crypto_generichash_update(&hash_state, buf, state.start);
  crypto_generichash_final(&hash_state, out, HC_CRYPTO_HASH_SIZE);

  free(buf);
  return 0;
}
