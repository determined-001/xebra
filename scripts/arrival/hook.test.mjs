// node --test scripts/arrival/hook.test.mjs
// The vector below is also asserted by the contract (contracts/stellar-arrival/src/parse_test.rs,
// `the_builder_vector_parses`): change the layout in one place and the other fails.
import assert from "node:assert/strict";
import { test } from "node:test";
import { buildArrivalHook, contractBytes32 } from "./hook.mjs";

const G = "GA5ZSEJYB37JRC5AVCIA5MOP4RHTM335X2KGX3IHOJAPP5RE34K4KZVN";
const M = "MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAAAAAABUTGI4";
const ADAPTER = "CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU";

const word = (hex) => Buffer.from(hex, "hex");

test("a deposit hook is header, beneficiary, then action, adapter, min_shares, fee", () => {
  const hook = buildArrivalHook({
    beneficiary: G,
    fee: 1_000_000n,
    deposit: { adapter: ADAPTER, minShares: 990_000_000n },
  });
  assert.equal(hook.length, 156);
  assert.deepEqual(hook.subarray(0, 24), Buffer.alloc(24));
  assert.equal(hook.readUInt32BE(24), 0);
  assert.equal(hook.readUInt32BE(28), 56);
  assert.equal(hook.subarray(32, 88).toString(), G);
  assert.equal(hook.readUInt32BE(88), 1);
  assert.deepEqual(hook.subarray(92, 124), contractBytes32(ADAPTER));
  assert.deepEqual(hook.subarray(124, 140), word("0000000000000000000000003b023380"));
  assert.deepEqual(hook.subarray(140), word("000000000000000000000000000f4240"));
});

test("a delivery hook zeroes the adapter and min_shares, and takes an M address", () => {
  const hook = buildArrivalHook({ beneficiary: M, fee: 5n });
  assert.equal(hook.length, 169);
  assert.equal(hook.readUInt32BE(28), 69);
  assert.equal(hook.readUInt32BE(101), 0);
  assert.deepEqual(hook.subarray(105, 153), Buffer.alloc(48));
});

test("a bad address or amount is refused here, before anything is burned", () => {
  const ok = { beneficiary: G, fee: 0n };
  for (const bad of [
    { beneficiary: `${G.slice(0, -1)}A` },
    { beneficiary: "not an address" },
    { fee: -1n },
    { fee: 1 },
    { fee: 1n << 127n },
    { deposit: { adapter: G, minShares: 0n } },
    { deposit: { adapter: ADAPTER, minShares: -1n } },
  ]) {
    assert.throws(() => buildArrivalHook({ ...ok, ...bad }), Object.keys(bad)[0]);
  }
});
