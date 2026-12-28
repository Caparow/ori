import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {DecisionSummary, DecisionSummary_JsonCodec, DecisionSummary_UEBACodec} from '../../DecisionSummary'
import {UnavailableProject, UnavailableProject_JsonCodec, UnavailableProject_UEBACodec} from '../../UnavailableProject'

export class Out implements BaboonGeneratedLatest {
    private readonly _project: string | undefined;
    private readonly _generation: bigint | undefined;
    private readonly _items: Array<DecisionSummary>;
    private readonly _unavailable: Array<UnavailableProject>;
    private readonly _nextProject: string | undefined;
    private readonly _nextCursor: string | undefined;

    constructor(project: string | undefined, generation: bigint | undefined, items: Array<DecisionSummary>, unavailable: Array<UnavailableProject>, nextProject: string | undefined, nextCursor: string | undefined) {
        this._project = project
        this._generation = generation
        this._items = items
        this._unavailable = unavailable
        this._nextProject = nextProject
        this._nextCursor = nextCursor
    }

    public get project(): string | undefined {
        return this._project;
    }
    public get generation(): bigint | undefined {
        return this._generation;
    }
    public get items(): Array<DecisionSummary> {
        return this._items;
    }
    public get unavailable(): Array<UnavailableProject> {
        return this._unavailable;
    }
    public get nextProject(): string | undefined {
        return this._nextProject;
    }
    public get nextCursor(): string | undefined {
        return this._nextCursor;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project !== undefined ? this._project : undefined,
            generation: this._generation !== undefined ? this._generation : undefined,
            items: this._items,
            unavailable: this._unavailable,
            nextProject: this._nextProject !== undefined ? this._nextProject : undefined,
            nextCursor: this._nextCursor !== undefined ? this._nextCursor : undefined
        };
    }

    public with(overrides: {project?: string | undefined; generation?: bigint | undefined; items?: Array<DecisionSummary>; unavailable?: Array<UnavailableProject>; nextProject?: string | undefined; nextCursor?: string | undefined}): Out {
        return new Out(
            'project' in overrides ? overrides.project! : this._project,
            'generation' in overrides ? overrides.generation! : this._generation,
            'items' in overrides ? overrides.items! : this._items,
            'unavailable' in overrides ? overrides.unavailable! : this._unavailable,
            'nextProject' in overrides ? overrides.nextProject! : this._nextProject,
            'nextCursor' in overrides ? overrides.nextCursor! : this._nextCursor
        );
    }

    public static fromPlain(obj: {project: string | undefined; generation: bigint | undefined; items: Array<DecisionSummary>; unavailable: Array<UnavailableProject>; nextProject: string | undefined; nextCursor: string | undefined}): Out {
        return new Out(
            obj.project,
            obj.generation,
            obj.items,
            obj.unavailable,
            obj.nextProject,
            obj.nextCursor
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/DecisionService/taskDecisions#out'
    public baboonTypeIdentifier() {
        return Out.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Out.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Out.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Out.BaboonMinReaderVersions
    }
    public static jsonCodec(): Out_JsonCodec {
        return Out_JsonCodec.instance
    }
    public static binCodec(): Out_UEBACodec {
        return Out_UEBACodec.instance
    }
}

export class Out_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Out): unknown {
        if (this !== Out_JsonCodec.lazyInstance.value) {
          return Out_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project === undefined ? null : value.project,
            "generation": value.generation === undefined ? null : value.generation.toString(),
            "items": Array.from(value.items).map(item => DecisionSummary_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "unavailable": Array.from(value.unavailable).map(item => UnavailableProject_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "nextProject": value.nextProject === undefined ? null : value.nextProject,
            "nextCursor": value.nextCursor === undefined ? null : value.nextCursor,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Out {
        if (this !== Out_JsonCodec .lazyInstance.value) {
            return Out_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Out (
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["generation"] === undefined || obj["generation"] === null ? undefined : obj["generation"] === undefined || obj["generation"] === null ? undefined : BaboonInt64.read(obj["generation"], "i64/u64"),
            (obj["items"] as unknown[]).map(item => DecisionSummary_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            (obj["unavailable"] as unknown[]).map(item => UnavailableProject_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["nextProject"] === undefined || obj["nextProject"] === null ? undefined : obj["nextProject"] === undefined || obj["nextProject"] === null ? undefined : obj["nextProject"] as string,
            obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] === undefined || obj["nextCursor"] === null ? undefined : obj["nextCursor"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/DecisionService/taskDecisions#out'
    public baboonTypeIdentifier() {
        return Out_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_JsonCodec())
    public static get instance(): Out_JsonCodec {
        return Out_JsonCodec.lazyInstance.value
    }
}

export class Out_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void {
        if (this !== Out_UEBACodec.lazyInstance.value) {
            Out_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.project === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.project);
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
                BinTools.writeI32(buffer, Array.from(value.items).length);
            for (const item of value.items) {
                DecisionSummary_UEBACodec.instance.encode(ctx, item, buffer);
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
                BinTools.writeI32(buffer, Array.from(value.unavailable).length);
            for (const item of value.unavailable) {
                UnavailableProject_UEBACodec.instance.encode(ctx, item, buffer);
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
                if (value.nextProject === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.nextProject);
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
                if (value.nextCursor === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.nextCursor);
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
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            if (value.generation === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.generation);
            }
            BinTools.writeI32(writer, Array.from(value.items).length);
            for (const item of value.items) {
                DecisionSummary_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI32(writer, Array.from(value.unavailable).length);
            for (const item of value.unavailable) {
                UnavailableProject_UEBACodec.instance.encode(ctx, item, writer);
            }
            if (value.nextProject === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.nextProject);
            }
            if (value.nextCursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.nextCursor);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out {
        if (this !== Out_UEBACodec .lazyInstance.value) {
            return Out_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 6);
        if (ctx.useIndices && indexCount !== 6) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const generation = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const items = Array.from({ length: BinTools.readI32(reader) }, () => DecisionSummary_UEBACodec.instance.decode(ctx, reader));
        const unavailable = Array.from({ length: BinTools.readI32(reader) }, () => UnavailableProject_UEBACodec.instance.decode(ctx, reader));
        const nextProject = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const nextCursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new Out(
            project,
            generation,
            items,
            unavailable,
            nextProject,
            nextCursor,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/DecisionService/taskDecisions#out'
    public baboonTypeIdentifier() {
        return Out_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_UEBACodec())
    public static get instance(): Out_UEBACodec {
        return Out_UEBACodec.lazyInstance.value
    }
}