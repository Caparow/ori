import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class In implements BaboonGeneratedLatest {
    private readonly _all: boolean | undefined;
    private readonly _cursor: string | undefined;
    private readonly _direct: boolean | undefined;
    private readonly _interleave: boolean | undefined;
    private readonly _limit: bigint | undefined;
    private readonly _project: string | undefined;
    private readonly _projectOrder: Array<string> | undefined;
    private readonly _state: string | undefined;
    private readonly _task: string | undefined;
    private readonly _text: string | undefined;

    constructor(all: boolean | undefined, cursor: string | undefined, direct: boolean | undefined, interleave: boolean | undefined, limit: bigint | undefined, project: string | undefined, projectOrder: Array<string> | undefined, state: string | undefined, task: string | undefined, text: string | undefined) {
        this._all = all
        this._cursor = cursor
        this._direct = direct
        this._interleave = interleave
        this._limit = limit
        this._project = project
        this._projectOrder = projectOrder
        this._state = state
        this._task = task
        this._text = text
    }

    public get all(): boolean | undefined {
        return this._all;
    }
    public get cursor(): string | undefined {
        return this._cursor;
    }
    public get direct(): boolean | undefined {
        return this._direct;
    }
    public get interleave(): boolean | undefined {
        return this._interleave;
    }
    public get limit(): bigint | undefined {
        return this._limit;
    }
    public get project(): string | undefined {
        return this._project;
    }
    public get projectOrder(): Array<string> | undefined {
        return this._projectOrder;
    }
    public get state(): string | undefined {
        return this._state;
    }
    public get task(): string | undefined {
        return this._task;
    }
    public get text(): string | undefined {
        return this._text;
    }

    public toJSON(): Record<string, unknown> {
        return {
            all: this._all !== undefined ? this._all : undefined,
            cursor: this._cursor !== undefined ? this._cursor : undefined,
            direct: this._direct !== undefined ? this._direct : undefined,
            interleave: this._interleave !== undefined ? this._interleave : undefined,
            limit: this._limit !== undefined ? this._limit : undefined,
            project: this._project !== undefined ? this._project : undefined,
            projectOrder: this._projectOrder !== undefined ? this._projectOrder : undefined,
            state: this._state !== undefined ? this._state : undefined,
            task: this._task !== undefined ? this._task : undefined,
            text: this._text !== undefined ? this._text : undefined
        };
    }

    public with(overrides: {all?: boolean | undefined; cursor?: string | undefined; direct?: boolean | undefined; interleave?: boolean | undefined; limit?: bigint | undefined; project?: string | undefined; projectOrder?: Array<string> | undefined; state?: string | undefined; task?: string | undefined; text?: string | undefined}): In {
        return new In(
            'all' in overrides ? overrides.all! : this._all,
            'cursor' in overrides ? overrides.cursor! : this._cursor,
            'direct' in overrides ? overrides.direct! : this._direct,
            'interleave' in overrides ? overrides.interleave! : this._interleave,
            'limit' in overrides ? overrides.limit! : this._limit,
            'project' in overrides ? overrides.project! : this._project,
            'projectOrder' in overrides ? overrides.projectOrder! : this._projectOrder,
            'state' in overrides ? overrides.state! : this._state,
            'task' in overrides ? overrides.task! : this._task,
            'text' in overrides ? overrides.text! : this._text
        );
    }

    public static fromPlain(obj: {all: boolean | undefined; cursor: string | undefined; direct: boolean | undefined; interleave: boolean | undefined; limit: bigint | undefined; project: string | undefined; projectOrder: Array<string> | undefined; state: string | undefined; task: string | undefined; text: string | undefined}): In {
        return new In(
            obj.all,
            obj.cursor,
            obj.direct,
            obj.interleave,
            obj.limit,
            obj.project,
            obj.projectOrder,
            obj.state,
            obj.task,
            obj.text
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
    public static readonly BaboonTypeIdentifier = 'ori.api/DecisionService/taskDecisions#in'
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
            "all": value.all === undefined ? null : value.all,
            "cursor": value.cursor === undefined ? null : value.cursor,
            "direct": value.direct === undefined ? null : value.direct,
            "interleave": value.interleave === undefined ? null : value.interleave,
            "limit": value.limit === undefined ? null : value.limit.toString(),
            "project": value.project === undefined ? null : value.project,
            "projectOrder": value.projectOrder === undefined ? null : Array.from(value.projectOrder),
            "state": value.state === undefined ? null : value.state,
            "task": value.task === undefined ? null : value.task,
            "text": value.text === undefined ? null : value.text,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] as boolean,
            obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] as string,
            obj["direct"] === undefined || obj["direct"] === null ? undefined : obj["direct"] === undefined || obj["direct"] === null ? undefined : obj["direct"] as boolean,
            obj["interleave"] === undefined || obj["interleave"] === null ? undefined : obj["interleave"] === undefined || obj["interleave"] === null ? undefined : obj["interleave"] as boolean,
            obj["limit"] === undefined || obj["limit"] === null ? undefined : obj["limit"] === undefined || obj["limit"] === null ? undefined : BaboonInt64.read(obj["limit"], "i64/u64"),
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["projectOrder"] === undefined || obj["projectOrder"] === null ? undefined : obj["projectOrder"] === undefined || obj["projectOrder"] === null ? undefined : (obj["projectOrder"] as unknown[]).map(item => item as string),
            obj["state"] === undefined || obj["state"] === null ? undefined : obj["state"] === undefined || obj["state"] === null ? undefined : obj["state"] as string,
            obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] as string,
            obj["text"] === undefined || obj["text"] === null ? undefined : obj["text"] === undefined || obj["text"] === null ? undefined : obj["text"] as string,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/DecisionService/taskDecisions#in'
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
                if (value.cursor === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.cursor);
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
                if (value.direct === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.direct);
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
                if (value.interleave === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.interleave);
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
                if (value.limit === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.limit);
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
                if (value.projectOrder === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.projectOrder).length);
                for (const item of value.projectOrder) {
                    BinTools.writeString(buffer, item);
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
                if (value.state === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.state);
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
                if (value.task === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.task);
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
                if (value.text === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.text);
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
            if (value.all === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.all);
            }
            if (value.cursor === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.cursor);
            }
            if (value.direct === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.direct);
            }
            if (value.interleave === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.interleave);
            }
            if (value.limit === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.limit);
            }
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            if (value.projectOrder === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.projectOrder).length);
                for (const item of value.projectOrder) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.state === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.state);
            }
            if (value.task === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.task);
            }
            if (value.text === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.text);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 10);
        if (ctx.useIndices && indexCount !== 10) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const all = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const cursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const direct = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const interleave = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const limit = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const projectOrder = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const state = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const task = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const text = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new In(
            all,
            cursor,
            direct,
            interleave,
            limit,
            project,
            projectOrder,
            state,
            task,
            text,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/DecisionService/taskDecisions#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}