import type { BaboonCodecsFacade } from "./BaboonCodecsFacade";
/**
 * Codec context: pairs a `useIndices` flag with an optional `BaboonCodecsFacade` reference. The
 * facade is threaded through generated codec calls so the `any`-feature cross-format conversion
 * (UEBA <-> JSON) can resolve codecs by `(domain, version, typeid)` from an `AnyMeta` envelope.
 *
 * Was an `enum` in earlier TS runtimes (matching Java pre-promotion). Promoted to a class so a
 * per-instance facade can be carried; the public-static `Default` / `Compact` / `Indexed`
 * singletons preserve call-site compatibility (`BaboonCodecContext.Compact` etc. still resolves
 * the same way; `ctx === BaboonCodecContext.Indexed` reference-equality still works).
 *
 * Mirrors PR 6.1 (Java) plumbing — Q6 option (a) in the design plan.
 */
/**
 * Which lower bound the WRITER publishes as the UEBA envelope's `domainVersionMinCompat` (the v1
 * binary envelope has a single bound slot; see docs/forward-compat.md, "Envelope integration
 * (UEBA)").
 *   - Strict: the byte-identical bound (`baboonSameInVersions()[0]`) — the default.
 *   - Tolerant: the prefix-read bound for the chosen index mode (`prefix-compact` for compact
 *     payloads, `prefix-any-mode` for indexed ones). Readers older than the writer then decode the
 *     payload with their newest codec, dropping the appended fields they do not know. A reader
 *     cannot distinguish such an envelope from a byte-identical one, so re-encoding intermediaries
 *     must run at the writer's version or newer.
 */
export declare enum ForwardWritePolicy {
    Strict = "strict",
    Tolerant = "tolerant"
}
/**
 * Which top-level binary envelope layout the WRITER emits (docs/spec/codec-envelope.md §2.1).
 *   - V1 (default): single bound slot (`domainVersionMinCompat`), value chosen by `ForwardWritePolicy`.
 *   - V2: JSON-equivalent layout carrying both the byte-identical bound and the prefix-read bound for
 *     the payload's index mode; the reader's `ForwardReadPolicy` then applies to binary exactly as it
 *     does to JSON. Only readers that know v2 can decode it.
 */
export declare enum BaboonEnvelopeVersion {
    V1 = "v1",
    V2 = "v2"
}
export declare class BaboonCodecContext {
    private readonly _useIndices;
    private readonly _forwardWritePolicy;
    private readonly _envelopeVersion;
    private readonly _facade;
    private constructor();
    get useIndices(): boolean;
    get forwardWritePolicy(): ForwardWritePolicy;
    get envelopeVersion(): BaboonEnvelopeVersion;
    get facade(): BaboonCodecsFacade | undefined;
    static readonly Indexed: BaboonCodecContext;
    static readonly Compact: BaboonCodecContext;
    static readonly Default: BaboonCodecContext;
    static withFacade(useIndices: boolean, facade: BaboonCodecsFacade): BaboonCodecContext;
    /** Fully specified context: index mode, writer-side forward policy, envelope layout and optional facade. */
    static custom(useIndices: boolean, forwardWritePolicy: ForwardWritePolicy, envelopeVersion: BaboonEnvelopeVersion, facade: BaboonCodecsFacade | undefined): BaboonCodecContext;
}
export declare class BaboonBinWriter {
    private buf;
    private view;
    private pos;
    constructor(initialCapacity?: number);
    private ensureCapacity;
    writeByte(value: number): void;
    writeI8(value: number): void;
    writeI16(value: number): void;
    writeI32(value: number): void;
    writeI64(value: bigint): void;
    writeU16(value: number): void;
    writeU32(value: number): void;
    writeU64(value: bigint): void;
    writeF32(value: number): void;
    writeF64(value: number): void;
    writeBytes(data: Uint8Array): void;
    writeAll(data: Uint8Array): void;
    position(): number;
    toBytes(): Uint8Array;
}
export declare class BaboonBinReader {
    private buf;
    private view;
    private pos;
    constructor(data: Uint8Array);
    readByte(): number;
    readBytes(length: number): Uint8Array;
    readI8(): number;
    readI16(): number;
    readI32(): number;
    readI64(): bigint;
    readU8(): number;
    readU16(): number;
    readU32(): number;
    readU64(): bigint;
    readF32(): number;
    readF64(): number;
    position(): number;
    remaining(): number;
}
export declare class BaboonDecimal {
    private readonly value;
    private constructor();
    static fromNumber(n: number): BaboonDecimal;
    static fromString(s: string): BaboonDecimal;
    toNumber(): number;
    toString(): string;
    toJSON(): number;
}
export declare class BaboonDateTimeUtc {
    readonly date: Date;
    private constructor();
    static fromISO(s: string): BaboonDateTimeUtc;
    static fromDate(d: Date): BaboonDateTimeUtc;
    static fromMillis(ms: number): BaboonDateTimeUtc;
    toISOString(): string;
    getTime(): number;
    toJSON(): string;
}
export declare class BaboonDateTimeOffset {
    readonly date: Date;
    readonly offsetMs: number;
    private constructor();
    static fromISO(s: string): BaboonDateTimeOffset;
    static fromDateAndOffset(d: Date, offsetMs: number): BaboonDateTimeOffset;
    private static parseOffsetMs;
    toISOString(): string;
    getTime(): number;
    toJSON(): string;
}
export declare class BaboonInt64 {
    static read(wire: unknown, what: string): bigint;
}
export declare class BinTools {
    static consumeIndex(reader: BaboonBinReader, expectedElements: number): number;
    static writeBool(writer: BaboonBinWriter, value: boolean): void;
    static writeByte(writer: BaboonBinWriter, value: number): void;
    static writeI8(writer: BaboonBinWriter, value: number): void;
    static writeI16(writer: BaboonBinWriter, value: number): void;
    static writeI32(writer: BaboonBinWriter, value: number): void;
    static writeI64(writer: BaboonBinWriter, value: bigint): void;
    static writeU8(writer: BaboonBinWriter, value: number): void;
    static writeU16(writer: BaboonBinWriter, value: number): void;
    static writeU32(writer: BaboonBinWriter, value: number): void;
    static writeU64(writer: BaboonBinWriter, value: bigint): void;
    static writeF32(writer: BaboonBinWriter, value: number): void;
    static writeF64(writer: BaboonBinWriter, value: number): void;
    static writeDecimal(writer: BaboonBinWriter, value: BaboonDecimal): void;
    static writeString(writer: BaboonBinWriter, value: string): void;
    static writeBytes(writer: BaboonBinWriter, value: Uint8Array): void;
    static writeUuid(writer: BaboonBinWriter, value: string): void;
    static writeTimestampUtc(writer: BaboonBinWriter, value: BaboonDateTimeUtc): void;
    static writeTimestampOffset(writer: BaboonBinWriter, value: BaboonDateTimeOffset): void;
    static readBool(reader: BaboonBinReader): boolean;
    static readByte(reader: BaboonBinReader): number;
    static readI8(reader: BaboonBinReader): number;
    static readI16(reader: BaboonBinReader): number;
    static readI32(reader: BaboonBinReader): number;
    static readI64(reader: BaboonBinReader): bigint;
    static readU8(reader: BaboonBinReader): number;
    static readU16(reader: BaboonBinReader): number;
    static readU32(reader: BaboonBinReader): number;
    static readU64(reader: BaboonBinReader): bigint;
    static readF32(reader: BaboonBinReader): number;
    static readF64(reader: BaboonBinReader): number;
    static readDecimal(reader: BaboonBinReader): BaboonDecimal;
    static readString(reader: BaboonBinReader): string;
    static readBytes(reader: BaboonBinReader): Uint8Array;
    static readUuid(reader: BaboonBinReader): string;
    static readTimestampUtc(reader: BaboonBinReader): BaboonDateTimeUtc;
    static readTimestampOffset(reader: BaboonBinReader): BaboonDateTimeOffset;
    static hexEncode(bytes: Uint8Array): string;
    static hexDecode(hex: string): Uint8Array;
}
export interface BaboonGenerated {
    baboonDomainVersion(): string;
    baboonDomainIdentifier(): string;
    baboonSameInVersions(): string[];
    /**
     * Forward-readability: newer domain versions whose encoded data THIS version's codec can
     * decode, mapped to the guarantee tier
     * ("identical" | "prefix-any-mode" | "prefix-compact" | "json-additive").
     * The prefix-* tiers hold only for top-level framed UEBA reads where the caller discards
     * the cursor after decoding.
     */
    baboonForwardReadable(): {
        readonly [version: string]: string;
    };
    /**
     * Writer-side inverse of `baboonForwardReadable`: guarantee tier -> oldest domain version
     * whose codec can decode THIS version's encoding of this type. The "identical" bound
     * equals `baboonSameInVersions()[0]`; the "json-additive" bound is published as `$rv`.
     */
    baboonMinReaderVersions(): {
        readonly [tier: string]: string;
    };
    baboonTypeIdentifier(): string;
}
export interface BaboonGeneratedLatest extends BaboonGenerated {
}
export interface BaboonAdtMemberMeta extends BaboonGenerated {
    baboonAdtTypeIdentifier(): string;
}
export interface BaboonMethodId {
    readonly serviceName: string;
    readonly methodName: string;
}
export type BaboonWiringError = {
    readonly tag: 'NoMatchingMethod';
    readonly method: BaboonMethodId;
} | {
    readonly tag: 'NoMatchingService';
    readonly method: BaboonMethodId;
} | {
    readonly tag: 'DuplicateService';
    readonly serviceName: string;
} | {
    readonly tag: 'DecoderFailed';
    readonly method: BaboonMethodId;
    readonly error: unknown;
} | {
    readonly tag: 'EncoderFailed';
    readonly method: BaboonMethodId;
    readonly error: unknown;
} | {
    readonly tag: 'CallFailed';
    readonly method: BaboonMethodId;
    readonly domainError: unknown;
};
export declare class BaboonWiringException extends Error {
    readonly error: BaboonWiringError;
    constructor(error: BaboonWiringError);
}
export interface IBaboonJsonService<R = Promise<string>> {
    readonly serviceName: string;
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): R;
}
export interface IBaboonUebaService<R = Promise<Uint8Array>> {
    readonly serviceName: string;
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): R;
}
export declare class JsonMuxer<R = Promise<string>> {
    private readonly table;
    constructor(...services: IBaboonJsonService<R>[]);
    register(service: IBaboonJsonService<R>): void;
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): R;
    serviceNames(): readonly string[];
}
export declare class UebaMuxer<R = Promise<Uint8Array>> {
    private readonly table;
    constructor(...services: IBaboonUebaService<R>[]);
    register(service: IBaboonUebaService<R>): void;
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): R;
    serviceNames(): readonly string[];
}
export interface IBaboonJsonServiceCtx<Ctx, R = Promise<string>> {
    readonly serviceName: string;
    invoke(method: BaboonMethodId, data: string, ctx: Ctx, codecCtx: BaboonCodecContext): R;
}
export interface IBaboonUebaServiceCtx<Ctx, R = Promise<Uint8Array>> {
    readonly serviceName: string;
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: Ctx, codecCtx: BaboonCodecContext): R;
}
export declare class JsonMuxerCtx<Ctx, R = Promise<string>> {
    private readonly table;
    constructor(...services: IBaboonJsonServiceCtx<Ctx, R>[]);
    register(service: IBaboonJsonServiceCtx<Ctx, R>): void;
    invoke(method: BaboonMethodId, data: string, ctx: Ctx, codecCtx: BaboonCodecContext): R;
    serviceNames(): readonly string[];
}
export declare class UebaMuxerCtx<Ctx, R = Promise<Uint8Array>> {
    private readonly table;
    constructor(...services: IBaboonUebaServiceCtx<Ctx, R>[]);
    register(service: IBaboonUebaServiceCtx<Ctx, R>): void;
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: Ctx, codecCtx: BaboonCodecContext): R;
    serviceNames(): readonly string[];
}
export type BaboonEither<L, R> = {
    readonly tag: 'Left';
    readonly value: L;
} | {
    readonly tag: 'Right';
    readonly value: R;
};
export interface AbstractConversion<From, To> {
    convert(from: From): To;
}
export interface AbstractBaboonConversions {
    versionsFrom(): string[];
    versionTo(): string;
}
export declare class Lazy<T> {
    private readonly initializer;
    private valueRef;
    private initialized;
    constructor(initializer: () => T);
    get value(): T;
    get isValueCreated(): boolean;
}
export declare class BaboonException extends Error {
    constructor(message: string, options?: {
        cause?: unknown;
    });
}
/**
 * Typed codec error hierarchy. Mirrors C# / Java sealed exception hierarchies. Subclasses are
 * brand-tagged via `kind` so consumers can `switch` on a discriminated string instead of relying
 * on `instanceof` (which is also fine, both forms work).
 */
export declare abstract class BaboonCodecException extends BaboonException {
    abstract readonly kind: "EncoderFailure" | "DecoderFailure" | "ConverterFailure" | "CodecNotFound" | "ConversionNotFound";
    constructor(message: string, options?: {
        cause?: unknown;
    });
}
export declare class BaboonEncoderFailure extends BaboonCodecException {
    readonly kind: "EncoderFailure";
    constructor(message: string, options?: {
        cause?: unknown;
    });
}
export declare class BaboonDecoderFailure extends BaboonCodecException {
    readonly kind: "DecoderFailure";
    constructor(message: string, options?: {
        cause?: unknown;
    });
}
export declare class BaboonConverterFailure extends BaboonCodecException {
    readonly kind: "ConverterFailure";
    constructor(message: string, options?: {
        cause?: unknown;
    });
}
export declare class BaboonCodecNotFound extends BaboonCodecException {
    readonly kind: "CodecNotFound";
    constructor(message: string);
}
export declare class BaboonConversionNotFound extends BaboonCodecException {
    readonly kind: "ConversionNotFound";
    constructor(message: string);
}
/**
 * Parsed semver-shaped version (`major.minor.patch`). Named `BaboonVersion` (not `Version`) to
 * avoid clashes with global / DOM `Version` ambient types — same defensive renaming as the
 * other runtimes (PR-08-D05 lesson).
 */
export declare class BaboonVersion {
    readonly major: number;
    readonly minor: number;
    readonly patch: number;
    constructor(major: number, minor: number, patch: number);
    compareTo(other: BaboonVersion): number;
    equals(other: BaboonVersion): boolean;
    toString(): string;
    static from(version: string): BaboonVersion;
    private static parse;
}
export declare class BaboonDomainVersion {
    readonly domainIdentifier: string;
    readonly domainVersion: string;
    constructor(domainIdentifier: string, domainVersion: string);
    version(): BaboonVersion;
    equals(other: BaboonDomainVersion): boolean;
    key(): string;
    toString(): string;
}
/**
 * Per-payload type-meta envelope written ahead of UEBA / JSON-encoded values. Mirrors C#/Java
 * `BaboonTypeMeta`. `domainVersionMinCompat` defaults to `domainVersion` when wire-omitted.
 *
 * `readMeta` (binary + JSON) returns `undefined` for unrecognised meta-versions per PR-08-D01:
 * an unknown `$mv` reads as "I cannot decode this" not "this is malformed", so the caller can
 * skip / forward-compat rather than throw.
 */
export declare class BaboonTypeMeta {
    readonly metaVersion: number;
    readonly domainIdentifier: string;
    readonly domainVersion: string;
    readonly domainVersionMinCompat: string;
    readonly typeIdentifier: string;
    /**
     * Oldest domain version whose JSON codec can decode the payload under the json-additive
     * contract (tolerant key lookup; fields unknown to that version are dropped). Always
     * <= domainVersionMinCompat. Published as `$rv` when it differs from the effective
     * minCompat; the binary v1 envelope does not carry it. Defaults to minCompat.
     */
    readonly domainVersionReadableMin: string;
    constructor(metaVersion: number, domainIdentifier: string, domainVersion: string, domainVersionMinCompat: string, typeIdentifier: string, domainVersionReadableMin?: string);
    static readonly JSON_READABLE_TIER = "json-additive";
    /** Tier keys of the UEBA prefix bounds in `baboonMinReaderVersions()`, per index mode. */
    static readonly UEBA_PREFIX_COMPACT_TIER = "prefix-compact";
    static readonly UEBA_PREFIX_ANY_MODE_TIER = "prefix-any-mode";
    versionRef(): BaboonDomainVersion;
    versionMinCompat(): BaboonDomainVersion | undefined;
    versionReadableMin(): BaboonDomainVersion | undefined;
    writeBin(writer: BaboonBinWriter): void;
    writeJson(): Record<string, unknown>;
    /**
     * Reflectively pulls the Baboon metadata fields off a generated value. Generated TS classes
     * expose `baboonDomainIdentifier()`, `baboonDomainVersion()`, `baboonTypeIdentifier()`,
     * `baboonSameInVersions()` and (for ADT branches) `baboonAdtTypeIdentifier()`. When the
     * caller's declared static type is the ADT trait — flagged via `useAdtIdentifier=true` — the
     * encoder envelope must use the ADT's type identifier so the decoder can dispatch. The
     * trait/branch decision is the caller's, mirroring Java's `declaredType` reflection check.
     *
     * PR-08-D02: `baboonSameInVersions()` MUST be non-empty for any registered type. We index
     * `[0]` directly so a violation throws rather than silently masquerading.
     */
    static from(value: BaboonGenerated, useAdtIdentifier?: boolean): BaboonTypeMeta;
    /**
     * Envelope for a UEBA payload written under `ctx`.
     *   - V1 layout: `from(value)`, with `domainVersionMinCompat` lowered to the prefix bound of the
     *     context's index mode when the writer policy is Tolerant (the single slot must carry it).
     *   - V2 layout: both bounds travel — `domainVersionMinCompat` stays byte-identical and
     *     `domainVersionReadableMin` carries the prefix bound; the writer policy is irrelevant.
     */
    static forBin(value: BaboonGenerated, ctx: BaboonCodecContext, useAdtIdentifier?: boolean): BaboonTypeMeta;
    private static isAdtMember;
    static readMeta(reader: BaboonBinReader): BaboonTypeMeta | undefined;
    static readMetaJson(json: unknown): BaboonTypeMeta | undefined;
    equals(other: BaboonTypeMeta): boolean;
}
export declare class BaboonTypeMetaCodec {
    static readonly META_VERSION_1: number;
    static readonly META_VERSION_2: number;
    /** Layout written by default (binary) and always (JSON `$mv`). */
    static readonly META_VERSION: number;
    /** v2 flags byte (codec-envelope.md §2.1.3): bit 0 — minCompat follows; bit 1 — readableMin follows. */
    private static readonly V2_FLAG_MIN_COMPAT;
    private static readonly V2_FLAG_READABLE_MIN;
    private static readonly V2_FLAGS_MASK;
    static readonly META_VERSION_KEY = "$mv";
    static readonly DOMAIN_IDENTIFIER_KEY = "$d";
    static readonly DOMAIN_VERSION_KEY = "$v";
    static readonly DOMAIN_VERSION_MIN_COMPAT_KEY = "$uv";
    static readonly DOMAIN_VERSION_READABLE_KEY = "$rv";
    static readonly TYPE_IDENTIFIER_KEY = "$t";
    static writeBin(meta: BaboonTypeMeta, writer: BaboonBinWriter): void;
    private static writeBinV1;
    private static writeBinV2;
    static readBin(reader: BaboonBinReader): BaboonTypeMeta | undefined;
    private static readBinV2;
    private static readBinV1;
    static writeJson(meta: BaboonTypeMeta): Record<string, unknown>;
    /**
     * Mirrors Scala/C#/Java (PR-08-D01): if `$mv` is present and not "1", reject (return
     * `undefined`); if absent, fall through to v1 read. JSON `$mv` is a string for parity with
     * the existing wire format across languages.
     */
    static readJson(json: unknown): BaboonTypeMeta | undefined;
}
/**
 * Marker interface implemented by all codec types. Lets the codec registry hold a heterogeneous
 * lazy-codec map keyed by type identifier without losing the ability to dispatch generically.
 * Mirrors Java `BaboonCodecData` / C# `IBaboonCodecData`.
 */
export interface BaboonCodecData {
}
export interface BaboonBinCodec<T> extends BaboonCodecData {
    encode(ctx: BaboonCodecContext, value: T, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): T;
}
export interface BaboonJsonCodec<T> extends BaboonCodecData {
    encode(ctx: BaboonCodecContext, value: T): unknown;
    decode(ctx: BaboonCodecContext, wire: unknown): T;
}
export interface BaboonMeta {
    sameInVersions(typeId: string): string[];
    /** Forward-readability per type: newer version -> guarantee tier (see BaboonGenerated.baboonForwardReadable). */
    forwardReadableVersions(typeId: string): {
        readonly [version: string]: string;
    };
}
/**
 * Shared codec-registry base. Holds a single map of `typeId -> Lazy<BaboonCodecData>` so the
 * facade's generic `getCodec` can iterate either the JSON or UEBA registry uniformly.
 * Mirrors C# `AbstractBaboonCodecs` / Java `AbstractBaboonCodecs`.
 */
export declare abstract class AbstractBaboonCodecs {
    private readonly codecs;
    protected registerData(typeId: string, codec: Lazy<BaboonCodecData>): void;
    find(typeId: string): Lazy<BaboonCodecData>;
    tryFind(typeId: string): Lazy<BaboonCodecData> | undefined;
}
export declare abstract class AbstractBaboonJsonCodecs extends AbstractBaboonCodecs {
    register(typeId: string, codec: Lazy<BaboonJsonCodec<unknown>>): void;
    getCodec<T>(typeId: string): BaboonJsonCodec<T>;
}
export declare abstract class AbstractBaboonUebaCodecs extends AbstractBaboonCodecs {
    register(typeId: string, codec: Lazy<BaboonBinCodec<unknown>>): void;
    getCodec<T>(typeId: string): BaboonBinCodec<T>;
}
/**
 * Returns a `BaboonDomainVersion` combining the domain identifier and version from a generated
 * value. Mirrors C# `BaboonExt.DomainVersion(g)`.
 */
export declare function domainVersion(g: BaboonGenerated): BaboonDomainVersion;
/**
 * Returns the first entry of `g.baboonSameInVersions()` — the oldest version in which this
 * type's schema has been unmodified. Mirrors C# `BaboonExt.BaboonUnmodifiedSinceVersion(g)`.
 *
 * Throws if `baboonSameInVersions()` is empty (codegen invariant violation).
 */
export declare function baboonUnmodifiedSinceVersion(g: BaboonGenerated): string;
/**
 * Returns the first entry of `meta.sameInVersions(typeId)` — the oldest version in which
 * the type identified by `typeId` has been unmodified. Mirrors C# `BaboonExt.UnmodifiedSinceVersion(meta, tpe)`.
 *
 * Throws if `sameInVersions()` returns an empty array (codegen invariant violation).
 */
export declare function unmodifiedSinceVersion(meta: BaboonMeta, typeId: string): string;
