#include <assert.h>
#include <stdio.h>
#include <string.h>

#include <hc.h>
#include <hc/crypto.h>

// The expected values were computed with hypercore-crypto, which libhc must
// stay compatible with.
static bool
equals_hex(const uint8_t *buf, size_t len, const char *hex) {
  if (strlen(hex) != len * 2) return false;

  for (size_t i = 0; i < len; i++) {
    unsigned int byte;
    if (sscanf(&hex[i * 2], "%2x", &byte) != 1 || buf[i] != byte) return false;
  }

  return true;
}

int
main() {
  assert(hc_init() >= 0);

  const uint8_t *msg = (const uint8_t *) "hello world";
  size_t msg_len = 11;

  uint8_t seed[HC_CRYPTO_KEY_SIZE];
  for (size_t i = 0; i < sizeof(seed); i++)
    seed[i] = (uint8_t) i;

  hc_crypto_keypair_t kp;
  hc_crypto_keypair(&kp, seed);
  assert(equals_hex(kp.public_key, HC_CRYPTO_KEY_SIZE, "03a107bff3ce10be1d70dd18e74bc09967e4d6309ba50d5f1ddc8664125531b8"));
  assert(hc_crypto_validate_keypair(&kp));

  uint8_t sig[HC_CRYPTO_SIGN_SIZE];
  hc_crypto_sign(sig, msg, msg_len, kp.secret_key);
  assert(equals_hex(sig, HC_CRYPTO_SIGN_SIZE, "c9e88a06c88855aa75f90bcfdc5a87b76a99c0d2044114b8931e72089e7b8c7ac6b4a9776b57326f2d781aa8da8821fe6b4c7296fde0b63ca24d7f6343ac6a0a"));
  assert(hc_crypto_verify(sig, msg, msg_len, kp.public_key));
  assert(!hc_crypto_verify(sig, (const uint8_t *) "hello worlD", msg_len, kp.public_key));

  hc_crypto_keypair_t random;
  hc_crypto_keypair(&random, NULL);
  assert(hc_crypto_validate_keypair(&random));

  random.public_key[0] ^= 0xff;
  assert(!hc_crypto_validate_keypair(&random));

  hc_crypto_node_t a = {.index = 0, .size = 11};
  hc_crypto_data(a.hash, msg, msg_len);
  assert(equals_hex(a.hash, HC_CRYPTO_HASH_SIZE, "9f1b578fd57a4df015493d2886aec9600eef913c3bb009768c7f0fb875996308"));

  hc_crypto_node_t b = {.index = 2, .size = 3};
  hc_crypto_data(b.hash, (const uint8_t *) "abc", 3);
  assert(equals_hex(b.hash, HC_CRYPTO_HASH_SIZE, "cf7315a0fc0e5d6ef3292bb080af8126e66fc8e73e2d2158204c8b158eb24759"));

  hc_crypto_node_t roots[2] = {{.index = 1, .size = 14}, {.index = 4, .size = 3}};
  hc_crypto_parent(roots[0].hash, &a, &b);
  assert(equals_hex(roots[0].hash, HC_CRYPTO_HASH_SIZE, "5d7e76e6dcd2f2bf078182a26d372946294661d699c1ed6caa1ea8a48dc3ebc6"));

  hc_hash_t out;
  hc_crypto_parent(out, &b, &a);
  assert(memcmp(out, roots[0].hash, HC_CRYPTO_HASH_SIZE) == 0);

  hc_crypto_data(roots[1].hash, (const uint8_t *) "xyz", 3);
  hc_crypto_tree(out, roots, 2);
  assert(equals_hex(out, HC_CRYPTO_HASH_SIZE, "90da98b835d9e42a12b01cb61d77fb039f37cb31f86e0b0eec9b50ddcb80cc84"));

  hc_crypto_hash(out, msg, msg_len);
  assert(equals_hex(out, HC_CRYPTO_HASH_SIZE, "256c83b297114d201b30179f3f0ef0cace9783622da5974326b436178aeef610"));

  hc_crypto_discovery_key(out, seed);
  assert(equals_hex(out, HC_CRYPTO_HASH_SIZE, "b74b6d642892501cca569ff03d3bd21d9db9768a3c12a5516a4a80a7bebad901"));

  uint8_t rnd[32] = {0};
  uint8_t zeros[32] = {0};
  hc_crypto_random_bytes(rnd, sizeof(rnd));
  assert(memcmp(rnd, zeros, sizeof(rnd)) != 0);

  return 0;
}
