import { BaboonBinReader, BaboonBinWriter, BaboonCodecException } from "./BaboonSharedRuntime";
import type { BaboonEither, BaboonCodecContext } from "./BaboonSharedRuntime";
/**
 * Locked four-byte / six-kind meta envelope for `any`-typed payloads.
 *
 * Invariants (enforced by `createAnyMeta`):
 *   - bit 2 (DOMAIN_BIT, 0x04) set <-> domain != null
 *   - bit 1 (VERSION_BIT, 0x02) set <-> version != null
 *   - bit 0 (TYPEID_BIT, 0x01) set <-> typeid != null
 *   - kind in {0x00, 0x01, 0x02, 0x03, 0x06, 0x07} — 0x04 / 0x05 reserved (PR-04-D01)
 *
 * The `AnyMeta` interface is `readonly` and frozen at construction so any value passed around the
 * runtime preserves the validated invariant. All construction must go through `createAnyMeta`.
 */
export interface AnyMeta {
    readonly kind: number;
    readonly domain: string | null;
    readonly version: string | null;
    readonly typeid: string | null;
}
/**
 * Validating factory for `AnyMeta`. Throws `Error` (not `BaboonCodecException`) for invariant
 * violations — this is a programmer/wire-bug detector, not a decoding error path.
 */
export declare function createAnyMeta(kind: number, domain: string | null, version: string | null, typeid: string | null): AnyMeta;
export declare function anyMetaEquals(a: AnyMeta, b: AnyMeta): boolean;
/**
 * Language-surface ADT for `any`-typed fields. Carries a meta envelope plus a payload in either
 * binary (UEBA) or JSON form. Modelled as a tag-discriminated union — TS idiom for sealed
 * hierarchies — so consumers can `switch (x.tag)` exhaustively.
 */
export type AnyOpaque = {
    readonly tag: "Ueba";
    readonly meta: AnyMeta;
    readonly bytes: Uint8Array;
} | {
    readonly tag: "Json";
    readonly meta: AnyMeta;
    readonly json: unknown;
};
export declare function anyOpaqueUeba(meta: AnyMeta, bytes: Uint8Array): AnyOpaque;
export declare function anyOpaqueJson(meta: AnyMeta, json: unknown): AnyOpaque;
/**
 * Content equality for `AnyOpaque`. PR-05-D08: `Uint8Array` `===` is reference-identity, so a
 * naive structural check fails on bytewise-equal arrays from different sources. JSON content is
 * compared via `jsonContentEquals` (recursive deep equal — JSON has no shared semantics with TS
 * reference identity beyond primitives).
 */
export declare function anyOpaqueEquals(a: AnyOpaque, b: AnyOpaque): boolean;
export declare function uint8ArrayEquals(a: Uint8Array, b: Uint8Array): boolean;
/**
 * Static helper for `AnyMeta` binary + JSON serialisation. Members keep PR-locked names: bit
 * masks (`DOMAIN_BIT` / `VERSION_BIT` / `TYPEID_BIT`) and JSON envelope keys (`$ak` / `$ad` /
 * `$av` / `$at` / `$c`) match every other runtime.
 *
 * `readBin` / `writeBin` trust the wire and throw on bad input. `readJson` returns
 * `BaboonEither<BaboonCodecException, AnyMeta>` per PR-04-D02 — JSON decode is user-facing and
 * threads errors instead of throwing.
 */
export declare const AnyMetaCodec: Readonly<{
    DOMAIN_BIT: 4;
    VERSION_BIT: 2;
    TYPEID_BIT: 1;
    ANY_KIND_KEY: "$ak";
    ANY_DOMAIN_KEY: "$ad";
    ANY_VERSION_KEY: "$av";
    ANY_TYPEID_KEY: "$at";
    ANY_CONTENT_KEY: "$c";
    VALID_KINDS: ReadonlySet<number>;
    writeBin(meta: AnyMeta, writer: BaboonBinWriter): void;
    readBin(reader: BaboonBinReader): AnyMeta;
    /**
     * PR-05-D01: read meta and report bytes consumed. Callers that know the on-wire `meta-length`
     * window can skip any trailing bytes left in it — that's how the wire format keeps forward-
     * compat with future meta extensions. We compute the byte-count by snapshotting reader
     * positions before/after, mirroring Java's `CountingInputStream` outcome.
     */
    readBinWithLength(reader: BaboonBinReader): {
        meta: AnyMeta;
        bytesRead: number;
    };
    /**
     * Always returns a plain JS object (never `null`/array). The JSON encoder envelope build
     * relies on this invariant — adding `$c` content into a non-object would silently lose the
     * key (PR-08-D06 analog).
     */
    writeJson(meta: AnyMeta): Record<string, unknown>;
    readJson(json: unknown): BaboonEither<BaboonCodecException, AnyMeta>;
}>;
export declare function encodeAnyJsonField(ctx: BaboonCodecContext, expectedKind: number, staticDomain: string | undefined, staticVersion: string | undefined, staticTypeid: string | undefined, value: AnyOpaque): unknown;
export declare function decodeAnyJsonField(expectedKind: number, wire: unknown): AnyOpaque;
export declare function encodeAnyUebaField(ctx: BaboonCodecContext, writer: BaboonBinWriter, expectedKind: number, staticDomain: string | undefined, staticVersion: string | undefined, staticTypeid: string | undefined, value: AnyOpaque): void;
export declare function decodeAnyUebaField(reader: BaboonBinReader, expectedKind: number): AnyOpaque;
