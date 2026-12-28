import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class In implements BaboonGeneratedLatest {
    private readonly _activeOnly: boolean | undefined;
    private readonly _all: boolean | undefined;
    private readonly _archived: boolean | undefined;
    private readonly _excludeDecisions: boolean | undefined;
    private readonly _project: string | undefined;
    private readonly _view: string | undefined;

    constructor(activeOnly: boolean | undefined, all: boolean | undefined, archived: boolean | undefined, excludeDecisions: boolean | undefined, project: string | undefined, view: string | undefined) {
        this._activeOnly = activeOnly
        this._all = all
        this._archived = archived
        this._excludeDecisions = excludeDecisions
        this._project = project
        this._view = view
    }

    public get activeOnly(): boolean | undefined {
        return this._activeOnly;
    }
    public get all(): boolean | undefined {
        return this._all;
    }
    public get archived(): boolean | undefined {
        return this._archived;
    }
    public get excludeDecisions(): boolean | undefined {
        return this._excludeDecisions;
    }
    public get project(): string | undefined {
        return this._project;
    }
    public get view(): string | undefined {
        return this._view;
    }

    public toJSON(): Record<string, unknown> {
        return {
            activeOnly: this._activeOnly !== undefined ? this._activeOnly : undefined,
            all: this._all !== undefined ? this._all : undefined,
            archived: this._archived !== undefined ? this._archived : undefined,
            excludeDecisions: this._excludeDecisions !== undefined ? this._excludeDecisions : undefined,
            project: this._project !== undefined ? this._project : undefined,
            view: this._view !== undefined ? this._view : undefined
        };
    }

    public with(overrides: {activeOnly?: boolean | undefined; all?: boolean | undefined; archived?: boolean | undefined; excludeDecisions?: boolean | undefined; project?: string | undefined; view?: string | undefined}): In {
        return new In(
            'activeOnly' in overrides ? overrides.activeOnly! : this._activeOnly,
            'all' in overrides ? overrides.all! : this._all,
            'archived' in overrides ? overrides.archived! : this._archived,
            'excludeDecisions' in overrides ? overrides.excludeDecisions! : this._excludeDecisions,
            'project' in overrides ? overrides.project! : this._project,
            'view' in overrides ? overrides.view! : this._view
        );
    }

    public static fromPlain(obj: {activeOnly: boolean | undefined; all: boolean | undefined; archived: boolean | undefined; excludeDecisions: boolean | undefined; project: string | undefined; view: string | undefined}): In {
        return new In(
            obj.activeOnly,
            obj.all,
            obj.archived,
            obj.excludeDecisions,
            obj.project,
            obj.view
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskTags#in'
    public baboonTypeIdentifier() {
        return In.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return In.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return In.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return In.BaboonMinReaderVersions
    }
    public static jsonCodec(): In_JsonCodec {
        return In_JsonCodec.instance
    }
    public static binCodec(): In_UEBACodec {
        return In_UEBACodec.instance
    }
}

export class In_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: In): unknown {
        if (this !== In_JsonCodec.lazyInstance.value) {
          return In_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "activeOnly": value.activeOnly === undefined ? null : value.activeOnly,
            "all": value.all === undefined ? null : value.all,
            "archived": value.archived === undefined ? null : value.archived,
            "excludeDecisions": value.excludeDecisions === undefined ? null : value.excludeDecisions,
            "project": value.project === undefined ? null : value.project,
            "view": value.view === undefined ? null : value.view,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["activeOnly"] === undefined || obj["activeOnly"] === null ? undefined : obj["activeOnly"] === undefined || obj["activeOnly"] === null ? undefined : obj["activeOnly"] as boolean,
            obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] as boolean,
            obj["archived"] === undefined || obj["archived"] === null ? undefined : obj["archived"] === undefined || obj["archived"] === null ? undefined : obj["archived"] as boolean,
            obj["excludeDecisions"] === undefined || obj["excludeDecisions"] === null ? undefined : obj["excludeDecisions"] === undefined || obj["excludeDecisions"] === null ? undefined : obj["excludeDecisions"] as boolean,
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["view"] === undefined || obj["view"] === null ? undefined : obj["view"] === undefined || obj["view"] === null ? undefined : obj["view"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskTags#in'
    public baboonTypeIdentifier() {
        return In_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_JsonCodec())
    public static get instance(): In_JsonCodec {
        return In_JsonCodec.lazyInstance.value
    }
}

export class In_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void {
        if (this !== In_UEBACodec.lazyInstance.value) {
            In_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.activeOnly === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.activeOnly);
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
                if (value.all === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.all);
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
                if (value.archived === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.archived);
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
                if (value.excludeDecisions === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.excludeDecisions);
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
                if (value.view === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.view);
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
            if (value.activeOnly === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.activeOnly);
            }
            if (value.all === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.all);
            }
            if (value.archived === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.archived);
            }
            if (value.excludeDecisions === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.excludeDecisions);
            }
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            if (value.view === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.view);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 6);
        if (ctx.useIndices && indexCount !== 6) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const activeOnly = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const all = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const archived = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const excludeDecisions = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const view = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new In(
            activeOnly,
            all,
            archived,
            excludeDecisions,
            project,
            view,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskTags#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}