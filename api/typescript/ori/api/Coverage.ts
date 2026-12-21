import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Failure, Failure_JsonCodec, Failure_UEBACodec} from './Failure'
import {UnavailableSource, UnavailableSource_JsonCodec, UnavailableSource_UEBACodec} from './UnavailableSource'

export class Coverage implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _state: string;
    private readonly _partial: boolean;
    private readonly _unavailableCount: bigint;
    private readonly _pendingFiles: bigint;
    private readonly _error: Failure | undefined;
    private readonly _semanticPending: bigint | undefined;
    private readonly _semanticReady: boolean | undefined;
    private readonly _semanticError: string | undefined;
    private readonly _generation: bigint | undefined;
    private readonly _indexedGeneration: bigint | undefined;
    private readonly _seq: bigint | undefined;
    private readonly _target: bigint | undefined;
    private readonly _states: Record<string, bigint> | undefined;
    private readonly _unavailableSources: Array<UnavailableSource> | undefined;

    constructor(project: string, state: string, partial: boolean, unavailableCount: bigint, pendingFiles: bigint, error: Failure | undefined, semanticPending: bigint | undefined, semanticReady: boolean | undefined, semanticError: string | undefined, generation: bigint | undefined, indexedGeneration: bigint | undefined, seq: bigint | undefined, target: bigint | undefined, states: Record<string, bigint> | undefined, unavailableSources: Array<UnavailableSource> | undefined) {
        this._project = project
        this._state = state
        this._partial = partial
        this._unavailableCount = unavailableCount
        this._pendingFiles = pendingFiles
        this._error = error
        this._semanticPending = semanticPending
        this._semanticReady = semanticReady
        this._semanticError = semanticError
        this._generation = generation
        this._indexedGeneration = indexedGeneration
        this._seq = seq
        this._target = target
        this._states = states
        this._unavailableSources = unavailableSources
    }

    public get project(): string {
        return this._project;
    }
    public get state(): string {
        return this._state;
    }
    public get partial(): boolean {
        return this._partial;
    }
    public get unavailableCount(): bigint {
        return this._unavailableCount;
    }
    public get pendingFiles(): bigint {
        return this._pendingFiles;
    }
    public get error(): Failure | undefined {
        return this._error;
    }
    public get semanticPending(): bigint | undefined {
        return this._semanticPending;
    }
    public get semanticReady(): boolean | undefined {
        return this._semanticReady;
    }
    public get semanticError(): string | undefined {
        return this._semanticError;
    }
    public get generation(): bigint | undefined {
        return this._generation;
    }
    public get indexedGeneration(): bigint | undefined {
        return this._indexedGeneration;
    }
    public get seq(): bigint | undefined {
        return this._seq;
    }
    public get target(): bigint | undefined {
        return this._target;
    }
    public get states(): Record<string, bigint> | undefined {
        return this._states;
    }
    public get unavailableSources(): Array<UnavailableSource> | undefined {
        return this._unavailableSources;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            state: this._state,
            partial: this._partial,
            unavailableCount: this._unavailableCount,
            pendingFiles: this._pendingFiles,
            error: this._error !== undefined ? this._error : undefined,
            semanticPending: this._semanticPending !== undefined ? this._semanticPending : undefined,
            semanticReady: this._semanticReady !== undefined ? this._semanticReady : undefined,
            semanticError: this._semanticError !== undefined ? this._semanticError : undefined,
            generation: this._generation !== undefined ? this._generation : undefined,
            indexedGeneration: this._indexedGeneration !== undefined ? this._indexedGeneration : undefined,
            seq: this._seq !== undefined ? this._seq : undefined,
            target: this._target !== undefined ? this._target : undefined,
            states: this._states !== undefined ? this._states : undefined,
            unavailableSources: this._unavailableSources !== undefined ? this._unavailableSources : undefined
        };
    }

    public with(overrides: {project?: string; state?: string; partial?: boolean; unavailableCount?: bigint; pendingFiles?: bigint; error?: Failure | undefined; semanticPending?: bigint | undefined; semanticReady?: boolean | undefined; semanticError?: string | undefined; generation?: bigint | undefined; indexedGeneration?: bigint | undefined; seq?: bigint | undefined; target?: bigint | undefined; states?: Record<string, bigint> | undefined; unavailableSources?: Array<UnavailableSource> | undefined}): Coverage {
        return new Coverage(
            'project' in overrides ? overrides.project! : this._project,
            'state' in overrides ? overrides.state! : this._state,
            'partial' in overrides ? overrides.partial! : this._partial,
            'unavailableCount' in overrides ? overrides.unavailableCount! : this._unavailableCount,
            'pendingFiles' in overrides ? overrides.pendingFiles! : this._pendingFiles,
            'error' in overrides ? overrides.error! : this._error,
            'semanticPending' in overrides ? overrides.semanticPending! : this._semanticPending,
            'semanticReady' in overrides ? overrides.semanticReady! : this._semanticReady,
            'semanticError' in overrides ? overrides.semanticError! : this._semanticError,
            'generation' in overrides ? overrides.generation! : this._generation,
            'indexedGeneration' in overrides ? overrides.indexedGeneration! : this._indexedGeneration,
            'seq' in overrides ? overrides.seq! : this._seq,
            'target' in overrides ? overrides.target! : this._target,
            'states' in overrides ? overrides.states! : this._states,
            'unavailableSources' in overrides ? overrides.unavailableSources! : this._unavailableSources
        );
    }

    public static fromPlain(obj: {project: string; state: string; partial: boolean; unavailableCount: bigint; pendingFiles: bigint; error: Failure | undefined; semanticPending: bigint | undefined; semanticReady: boolean | undefined; semanticError: string | undefined; generation: bigint | undefined; indexedGeneration: bigint | undefined; seq: bigint | undefined; target: bigint | undefined; states: Record<string, bigint> | undefined; unavailableSources: Array<UnavailableSource> | undefined}): Coverage {
        return new Coverage(
            obj.project,
            obj.state,
            obj.partial,
            obj.unavailableCount,
            obj.pendingFiles,
            obj.error,
            obj.semanticPending,
            obj.semanticReady,
            obj.semanticError,
            obj.generation,
            obj.indexedGeneration,
            obj.seq,
            obj.target,
            obj.states,
            obj.unavailableSources
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Coverage.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Coverage.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Coverage'
    public baboonTypeIdentifier() {
        return Coverage.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Coverage.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Coverage.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Coverage.BaboonMinReaderVersions
    }
    public static jsonCodec(): Coverage_JsonCodec {
        return Coverage_JsonCodec.instance
    }
    public static binCodec(): Coverage_UEBACodec {
        return Coverage_UEBACodec.instance
    }
}

export class Coverage_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Coverage): unknown {
        if (this !== Coverage_JsonCodec.lazyInstance.value) {
          return Coverage_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "state": value.state,
            "partial": value.partial,
            "unavailableCount": value.unavailableCount.toString(),
            "pendingFiles": value.pendingFiles.toString(),
            "error": value.error === undefined ? null : Failure_JsonCodec.instance.encode(BaboonCodecContext.Default, value.error),
            "semanticPending": value.semanticPending === undefined ? null : value.semanticPending.toString(),
            "semanticReady": value.semanticReady === undefined ? null : value.semanticReady,
            "semanticError": value.semanticError === undefined ? null : value.semanticError,
            "generation": value.generation === undefined ? null : value.generation.toString(),
            "indexedGeneration": value.indexedGeneration === undefined ? null : value.indexedGeneration.toString(),
            "seq": value.seq === undefined ? null : value.seq.toString(),
            "target": value.target === undefined ? null : value.target.toString(),
            "states": value.states === undefined ? null : Object.fromEntries(Object.entries(value.states).map(([k, v]) => [k, v.toString()])),
            "unavailableSources": value.unavailableSources === undefined ? null : Array.from(value.unavailableSources).map(item => UnavailableSource_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Coverage {
        if (this !== Coverage_JsonCodec .lazyInstance.value) {
            return Coverage_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Coverage (
            obj["project"] as string,
            obj["state"] as string,
            obj["partial"] as boolean,
            BaboonInt64.read(obj["unavailableCount"], "i64/u64"),
            BaboonInt64.read(obj["pendingFiles"], "i64/u64"),
            obj["error"] === undefined || obj["error"] === null ? undefined : obj["error"] === undefined || obj["error"] === null ? undefined : Failure_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["error"]),
            obj["semanticPending"] === undefined || obj["semanticPending"] === null ? undefined : obj["semanticPending"] === undefined || obj["semanticPending"] === null ? undefined : BaboonInt64.read(obj["semanticPending"], "i64/u64"),
            obj["semanticReady"] === undefined || obj["semanticReady"] === null ? undefined : obj["semanticReady"] === undefined || obj["semanticReady"] === null ? undefined : obj["semanticReady"] as boolean,
            obj["semanticError"] === undefined || obj["semanticError"] === null ? undefined : obj["semanticError"] === undefined || obj["semanticError"] === null ? undefined : obj["semanticError"] as string,
            obj["generation"] === undefined || obj["generation"] === null ? undefined : obj["generation"] === undefined || obj["generation"] === null ? undefined : BaboonInt64.read(obj["generation"], "i64/u64"),
            obj["indexedGeneration"] === undefined || obj["indexedGeneration"] === null ? undefined : obj["indexedGeneration"] === undefined || obj["indexedGeneration"] === null ? undefined : BaboonInt64.read(obj["indexedGeneration"], "i64/u64"),
            obj["seq"] === undefined || obj["seq"] === null ? undefined : obj["seq"] === undefined || obj["seq"] === null ? undefined : BaboonInt64.read(obj["seq"], "i64/u64"),
            obj["target"] === undefined || obj["target"] === null ? undefined : obj["target"] === undefined || obj["target"] === null ? undefined : BaboonInt64.read(obj["target"], "i64/u64"),
            obj["states"] === undefined || obj["states"] === null ? undefined : obj["states"] === undefined || obj["states"] === null ? undefined : Object.fromEntries(Object.entries(obj["states"] as Record<string, unknown>).map(([k, v]) => [k, BaboonInt64.read(v, "i64/u64")])),
            obj["unavailableSources"] === undefined || obj["unavailableSources"] === null ? undefined : obj["unavailableSources"] === undefined || obj["unavailableSources"] === null ? undefined : (obj["unavailableSources"] as unknown[]).map(item => UnavailableSource_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Coverage_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Coverage_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Coverage'
    public baboonTypeIdentifier() {
        return Coverage_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Coverage_JsonCodec())
    public static get instance(): Coverage_JsonCodec {
        return Coverage_JsonCodec.lazyInstance.value
    }
}

export class Coverage_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Coverage, writer: BaboonBinWriter): void {
        if (this !== Coverage_UEBACodec.lazyInstance.value) {
            Coverage_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.state);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.partial);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.unavailableCount);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.pendingFiles);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.error === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Failure_UEBACodec.instance.encode(ctx, value.error, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.semanticPending === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.semanticPending);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.semanticReady === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.semanticReady);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.semanticError === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.semanticError);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.generation === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.generation);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.indexedGeneration === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.indexedGeneration);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.seq === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.seq);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.target === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.target);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.states === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                {
                    const entries = Object.entries(value.states);
                    BinTools.writeI32(buffer, entries.length);
                    for (const [k, v] of entries) {
                        BinTools.writeString(buffer, k);
                        BinTools.writeI64(buffer, v);
                    }
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.unavailableSources === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.unavailableSources).length);
                for (const item of value.unavailableSources) {
                    UnavailableSource_UEBACodec.instance.encode(ctx, item, buffer);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.state);
            BinTools.writeBool(writer, value.partial);
            BinTools.writeI64(writer, value.unavailableCount);
            BinTools.writeI64(writer, value.pendingFiles);
            if (value.error === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Failure_UEBACodec.instance.encode(ctx, value.error, writer);
            }
            if (value.semanticPending === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.semanticPending);
            }
            if (value.semanticReady === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.semanticReady);
            }
            if (value.semanticError === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.semanticError);
            }
            if (value.generation === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.generation);
            }
            if (value.indexedGeneration === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.indexedGeneration);
            }
            if (value.seq === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.seq);
            }
            if (value.target === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.target);
            }
            if (value.states === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                {
                    const entries = Object.entries(value.states);
                    BinTools.writeI32(writer, entries.length);
                    for (const [k, v] of entries) {
                        BinTools.writeString(writer, k);
                        BinTools.writeI64(writer, v);
                    }
                }
            }
            if (value.unavailableSources === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.unavailableSources).length);
                for (const item of value.unavailableSources) {
                    UnavailableSource_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Coverage {
        if (this !== Coverage_UEBACodec .lazyInstance.value) {
            return Coverage_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 12);
        if (ctx.useIndices && indexCount !== 12) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const state = BinTools.readString(reader);
        const partial = BinTools.readBool(reader);
        const unavailableCount = BinTools.readI64(reader);
        const pendingFiles = BinTools.readI64(reader);
        const error = (BinTools.readByte(reader) === 0 ? undefined : Failure_UEBACodec.instance.decode(ctx, reader));
        const semanticPending = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const semanticReady = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const semanticError = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const generation = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const indexedGeneration = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const seq = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const target = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const states = (BinTools.readByte(reader) === 0 ? undefined : Object.fromEntries(Array.from({ length: BinTools.readI32(reader) }, () => [BinTools.readString(reader), BinTools.readI64(reader)] as const)));
        const unavailableSources = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => UnavailableSource_UEBACodec.instance.decode(ctx, reader)));
        return new Coverage(
            project,
            state,
            partial,
            unavailableCount,
            pendingFiles,
            error,
            semanticPending,
            semanticReady,
            semanticError,
            generation,
            indexedGeneration,
            seq,
            target,
            states,
            unavailableSources,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Coverage_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Coverage_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Coverage'
    public baboonTypeIdentifier() {
        return Coverage_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Coverage_UEBACodec())
    public static get instance(): Coverage_UEBACodec {
        return Coverage_UEBACodec.lazyInstance.value
    }
}