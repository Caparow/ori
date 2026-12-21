import { AbstractBaboonJsonCodecs, AbstractBaboonUebaCodecs, BaboonBinReader, BaboonCodecContext, BaboonCodecException, BaboonDomainVersion, BaboonTypeMeta, BaboonVersion } from "./BaboonSharedRuntime";
import type { AbstractBaboonConversions, BaboonEither, BaboonGenerated, BaboonGeneratedLatest, BaboonMeta } from "./BaboonSharedRuntime";
import type { AnyMeta, AnyOpaque } from "./BaboonAnyOpaque";
/**
 * How a reader treats JSON payloads written by a NEWER domain version than it registers.
 *   - Lossless: decode only when the envelope's `$uv` (byte-identical bound) reaches a registered
 *     version — the pre-`$rv` behavior.
 *   - Tolerant: additionally honor `$rv` (json-additive bound): decode with that version's codec,
 *     silently dropping fields this reader does not know. Re-encoding intermediaries must use
 *     Lossless or they truncate data for downstream consumers.
 */
export declare enum ForwardReadPolicy {
    Lossless = "lossless",
    Tolerant = "tolerant"
}
export declare class BaboonCodecsFacade {
    /**
     * Forward-read policy for JSON `$rv` and for binary v2 `readableMin`. Binary v1 envelopes carry one
     * bound whose meaning the WRITER fixed via `ForwardWritePolicy`; it is trusted whatever this policy says.
     */
    forwardReadPolicy: ForwardReadPolicy;
    private readonly versionsCodecsJson;
    private readonly versionsCodecsBin;
    private readonly versionsConversions;
    private readonly versionsMeta;
    /** domainIdentifier -> sorted list of registered domain-versions. */
    private readonly domainVersions;
    latest(domain: string): BaboonVersion;
    /** Bulk-merge another facade. Symmetric across runtimes. */
    registerFacade(other: BaboonCodecsFacade): void;
    /**
     * Register a `(json, ueba, conversions, meta)` 4-tuple for a domain version. Mirrors the Java
     * full-arity overload. Suppliers are wrapped in `Lazy` so registration is cheap and the
     * generator-side codec maps don't allocate until a value of that type round-trips.
     */
    register(domainVersion: BaboonDomainVersion, codecsJson: () => AbstractBaboonJsonCodecs, codecsBin: () => AbstractBaboonUebaCodecs, conversions: () => AbstractBaboonConversions, meta: () => BaboonMeta): BaboonDomainVersion;
    /** Codec-only registration. Conversions / meta can land in subsequent calls. */
    registerCodecs(domainVersion: BaboonDomainVersion, codecsJson: () => AbstractBaboonJsonCodecs, codecsBin: () => AbstractBaboonUebaCodecs): BaboonDomainVersion;
    registerCodecsAndMeta(domainVersion: BaboonDomainVersion, codecsJson: () => AbstractBaboonJsonCodecs, codecsBin: () => AbstractBaboonUebaCodecs, meta: () => BaboonMeta): BaboonDomainVersion;
    registerConversions(domainVersion: BaboonDomainVersion, conversions: () => AbstractBaboonConversions): BaboonDomainVersion;
    registerMeta(domainVersion: BaboonDomainVersion, meta: () => BaboonMeta): BaboonDomainVersion;
    /**
     * Startup-sanity check. Mirrors C# / Java verify(): rejects empty-registry facades and
     * requires conversions + meta for every registered version.
     */
    verify(): void;
    /**
     * PR-19-D02: pass `useAdtIdentifier=true` when encoding a value through an ADT-typed reference
     * so the meta envelope carries the ADT's type identifier rather than the concrete branch's.
     * Java/C#/Kotlin select this automatically from the static declared type; TS has no runtime
     * generics, so the caller must opt in. Default `false` preserves concrete-branch semantics.
     */
    encodeToBin(ctx: BaboonCodecContext, value: BaboonGenerated, typeMetaOverride?: BaboonTypeMeta, useAdtIdentifier?: boolean): BaboonEither<BaboonCodecException, Uint8Array>;
    decodeFromBin(input: BaboonBinReader | Uint8Array): BaboonEither<BaboonCodecException, BaboonGenerated>;
    /**
     * PR-19-D02: pass `useAdtIdentifier=true` when encoding a value through an ADT-typed reference
     * so the envelope carries the ADT's type identifier rather than the concrete branch's. Java /
     * C# / Kotlin select this automatically from the static declared type; TS has no runtime
     * generics, so the caller must opt in. Default `false` preserves concrete-branch semantics.
     */
    encodeToJson(ctx: BaboonCodecContext, value: BaboonGenerated, typeMetaOverride?: BaboonTypeMeta, useAdtIdentifier?: boolean): BaboonEither<BaboonCodecException, Record<string, unknown>>;
    decodeFromJson(value: unknown): BaboonEither<BaboonCodecException, BaboonGenerated>;
    /**
     * Decode an `AnyOpaque` payload via the registered codec for `(meta.domain, meta.version,
     * meta.typeid)`. User-facing — `meta` must carry all three components (variant A only). For
     * variants B/C/D1/D2/D3 use the cross-format helpers (`jsonToUebaBytes` / `uebaToJson`)
     * which accept static fallbacks. PR-04-D02: errors thread through `BaboonEither`.
     */
    decodeAny(opaque: AnyOpaque): BaboonEither<BaboonCodecException, BaboonGenerated>;
    /**
     * Cross-format helper: decode an `AnyOpaqueJson` payload via the registered JSON codec, then
     * re-encode it via the registered UEBA codec. The wire `meta` may omit components that the
     * field's static declaration already pins down (variants B/C/D1/D2/D3). The codec generator
     * passes the static fallbacks; runtime `meta.X` takes precedence over `staticX` (override
     * semantics — wire wins). Without static fallback only variant A would work — PR-06-D01.
     */
    jsonToUebaBytes(ctx: BaboonCodecContext, meta: AnyMeta, json: unknown, staticDomain?: string, staticVersion?: string, staticTypeid?: string): BaboonEither<BaboonCodecException, Uint8Array>;
    /** Cross-format helper symmetric to {@link jsonToUebaBytes}. See its doc for static-fallback contract. */
    uebaToJson(ctx: BaboonCodecContext, meta: AnyMeta, bytes: Uint8Array, staticDomain?: string, staticVersion?: string, staticTypeid?: string): BaboonEither<BaboonCodecException, unknown>;
    /**
     * Synthesise a `BaboonTypeMeta` from an `AnyMeta` plus optional static fallbacks. `AnyMeta`
     * does not carry a min-compat version; forward-version migration is unavailable for any-
     * payloads, so `domainVersionMinCompat = version`. `meta.X` takes precedence over `staticX`
     * (override semantics — wire data wins). `decodeAny` calls with all-undefined statics so its
     * variant-A-only contract is preserved.
     */
    private static buildSyntheticTypeMeta;
    /**
     * Cross-version conversion stub. The current TS `AbstractBaboonConversions` runtime interface
     * is a thin shape (`versionsFrom()` / `versionTo()`) — it does not yet expose a generic
     * `convertWithContext(value, fromClass, toClass)` like Java/C#. PR-17-D05 lesson: the simpler
     * pair-lookup shape ships now and a multi-step walk lands once generated TS conversions
     * expose a `convert(from)` dispatch hook. Until then this method reports a typed failure
     * rather than silently masquerading as success. PR 7.3/7.4 will land the generator-side hook
     * and the matching facade implementation.
     */
    convert<TFrom extends BaboonGenerated, TTo extends BaboonGenerated>(_value: TFrom, _fromTypeIdentifier: string, _toTypeIdentifier: string): BaboonEither<BaboonCodecException, TTo>;
    /**
     * Pre-evaluate all registered `Lazy` codec/conversion/meta entries by forcing their `.value`
     * accessor. The entries are iterated synchronously inside a `Promise.resolve().then(...)` so
     * the call returns immediately (fire-and-forget). Any exception thrown by a lazy initializer
     * is swallowed — preload is best-effort warm-up.
     *
     * Mirrors Scala `preload()` (Future { ... }.recover).
     */
    preload(): void;
    /**
     * Decode a binary envelope and immediately convert the result to the latest registered
     * version of `T`. Mirrors Scala `decodeFromBinLatest[T <: BaboonGeneratedLatest](reader)`.
     *
     * TS has no ClassTag, so the caller supplies `targetTypeIdentifier` — the Baboon-domain type
     * identifier string for `T` (e.g. `"my.domain/:#MyType"`). This is forwarded to `convert`;
     * once PR 7.3/7.4 lands the actual conversion walk, the identifier will be used to locate
     * the target codec. Until then `convert` returns a `BaboonConverterFailure` (stub).
     */
    decodeFromBinLatest<T extends BaboonGeneratedLatest>(input: BaboonBinReader | Uint8Array, targetTypeIdentifier: string): BaboonEither<BaboonCodecException, T>;
    /**
     * Decode a JSON envelope and immediately convert the result to the latest registered version
     * of `T`. Mirrors Scala `decodeFromJsonLatest[T <: BaboonGeneratedLatest](value: Json)`.
     *
     * The TS `decodeFromJson` returns `Left` both for unrecognised envelopes and for codec
     * failures (no `Option` wrapper). `decodeFromJsonLatest` preserves that contract: `Left`
     * propagates, `Right` is forwarded to `convert`. `targetTypeIdentifier` is the Baboon-domain
     * type identifier for `T`, forwarded to `convert` (see `decodeFromBinLatest` for rationale).
     */
    decodeFromJsonLatest<T extends BaboonGeneratedLatest>(value: unknown, targetTypeIdentifier: string): BaboonEither<BaboonCodecException, T>;
    private getBinCodec;
    private getJsonCodec;
    private getCodec;
    private static getCodecExact;
    private getCodecMaxCompat;
    private registerVersion;
}
