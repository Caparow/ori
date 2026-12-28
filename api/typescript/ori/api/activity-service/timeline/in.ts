import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class In implements BaboonGeneratedLatest {
    private readonly _groups: Array<string> | undefined;
    private readonly _all: boolean | undefined;
    private readonly _cursor: string | undefined;
    private readonly _descendants: boolean | undefined;
    private readonly _event: Array<string> | undefined;
    private readonly _limit: bigint | undefined;
    private readonly _project: string | undefined;
    private readonly _since: string | undefined;
    private readonly _task: string | undefined;
    private readonly _until: string | undefined;

    constructor(groups: Array<string> | undefined, all: boolean | undefined, cursor: string | undefined, descendants: boolean | undefined, event: Array<string> | undefined, limit: bigint | undefined, project: string | undefined, since: string | undefined, task: string | undefined, until: string | undefined) {
        this._groups = groups
        this._all = all
        this._cursor = cursor
        this._descendants = descendants
        this._event = event
        this._limit = limit
        this._project = project
        this._since = since
        this._task = task
        this._until = until
    }

    public get groups(): Array<string> | undefined {
        return this._groups;
    }
    public get all(): boolean | undefined {
        return this._all;
    }
    public get cursor(): string | undefined {
        return this._cursor;
    }
    public get descendants(): boolean | undefined {
        return this._descendants;
    }
    public get event(): Array<string> | undefined {
        return this._event;
    }
    public get limit(): bigint | undefined {
        return this._limit;
    }
    public get project(): string | undefined {
        return this._project;
    }
    public get since(): string | undefined {
        return this._since;
    }
    public get task(): string | undefined {
        return this._task;
    }
    public get until(): string | undefined {
        return this._until;
    }

    public toJSON(): Record<string, unknown> {
        return {
            groups: this._groups !== undefined ? this._groups : undefined,
            all: this._all !== undefined ? this._all : undefined,
            cursor: this._cursor !== undefined ? this._cursor : undefined,
            descendants: this._descendants !== undefined ? this._descendants : undefined,
            event: this._event !== undefined ? this._event : undefined,
            limit: this._limit !== undefined ? this._limit : undefined,
            project: this._project !== undefined ? this._project : undefined,
            since: this._since !== undefined ? this._since : undefined,
            task: this._task !== undefined ? this._task : undefined,
            until: this._until !== undefined ? this._until : undefined
        };
    }

    public with(overrides: {groups?: Array<string> | undefined; all?: boolean | undefined; cursor?: string | undefined; descendants?: boolean | undefined; event?: Array<string> | undefined; limit?: bigint | undefined; project?: string | undefined; since?: string | undefined; task?: string | undefined; until?: string | undefined}): In {
        return new In(
            'groups' in overrides ? overrides.groups! : this._groups,
            'all' in overrides ? overrides.all! : this._all,
            'cursor' in overrides ? overrides.cursor! : this._cursor,
            'descendants' in overrides ? overrides.descendants! : this._descendants,
            'event' in overrides ? overrides.event! : this._event,
            'limit' in overrides ? overrides.limit! : this._limit,
            'project' in overrides ? overrides.project! : this._project,
            'since' in overrides ? overrides.since! : this._since,
            'task' in overrides ? overrides.task! : this._task,
            'until' in overrides ? overrides.until! : this._until
        );
    }

    public static fromPlain(obj: {groups: Array<string> | undefined; all: boolean | undefined; cursor: string | undefined; descendants: boolean | undefined; event: Array<string> | undefined; limit: bigint | undefined; project: string | undefined; since: string | undefined; task: string | undefined; until: string | undefined}): In {
        return new In(
            obj.groups,
            obj.all,
            obj.cursor,
            obj.descendants,
            obj.event,
            obj.limit,
            obj.project,
            obj.since,
            obj.task,
            obj.until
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ActivityService/timeline#in'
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
            "groups": value.groups === undefined ? null : Array.from(value.groups),
            "all": value.all === undefined ? null : value.all,
            "cursor": value.cursor === undefined ? null : value.cursor,
            "descendants": value.descendants === undefined ? null : value.descendants,
            "event": value.event === undefined ? null : Array.from(value.event),
            "limit": value.limit === undefined ? null : value.limit.toString(),
            "project": value.project === undefined ? null : value.project,
            "since": value.since === undefined ? null : value.since,
            "task": value.task === undefined ? null : value.task,
            "until": value.until === undefined ? null : value.until,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["groups"] === undefined || obj["groups"] === null ? undefined : obj["groups"] === undefined || obj["groups"] === null ? undefined : (obj["groups"] as unknown[]).map(item => item as string),
            obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] === undefined || obj["all"] === null ? undefined : obj["all"] as boolean,
            obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] === undefined || obj["cursor"] === null ? undefined : obj["cursor"] as string,
            obj["descendants"] === undefined || obj["descendants"] === null ? undefined : obj["descendants"] === undefined || obj["descendants"] === null ? undefined : obj["descendants"] as boolean,
            obj["event"] === undefined || obj["event"] === null ? undefined : obj["event"] === undefined || obj["event"] === null ? undefined : (obj["event"] as unknown[]).map(item => item as string),
            obj["limit"] === undefined || obj["limit"] === null ? undefined : obj["limit"] === undefined || obj["limit"] === null ? undefined : BaboonInt64.read(obj["limit"], "i64/u64"),
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] as string,
            obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] as string,
            obj["until"] === undefined || obj["until"] === null ? undefined : obj["until"] === undefined || obj["until"] === null ? undefined : obj["until"] as string,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ActivityService/timeline#in'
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
                if (value.groups === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.groups).length);
                for (const item of value.groups) {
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
                if (value.descendants === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.descendants);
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
                if (value.event === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.event).length);
                for (const item of value.event) {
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
                if (value.since === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.since);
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
                if (value.until === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.until);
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
            if (value.groups === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.groups).length);
                for (const item of value.groups) {
                    BinTools.writeString(writer, item);
                }
            }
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
            if (value.descendants === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.descendants);
            }
            if (value.event === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.event).length);
                for (const item of value.event) {
                    BinTools.writeString(writer, item);
                }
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
            if (value.since === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.since);
            }
            if (value.task === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.task);
            }
            if (value.until === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.until);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 10);
        if (ctx.useIndices && indexCount !== 10) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const groups = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const all = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const cursor = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const descendants = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const event = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const limit = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const since = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const task = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const until = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new In(
            groups,
            all,
            cursor,
            descendants,
            event,
            limit,
            project,
            since,
            task,
            until,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ActivityService/timeline#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}