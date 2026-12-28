import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from '../../Author'
import {TaskTarget, TaskTarget_JsonCodec, TaskTarget_UEBACodec} from '../../TaskTarget'
import {TextChange, TextChange_JsonCodec, TextChange_UEBACodec} from '../../TextChange'

export class In implements BaboonGeneratedLatest {
    private readonly _addTags: Array<string> | undefined;
    private readonly _assignee: TextChange | undefined;
    private readonly _author: Author;
    private readonly _disposition: string | undefined;
    private readonly _items: Array<TaskTarget>;
    private readonly _project: string;
    private readonly _reason: string | undefined;
    private readonly _removeTags: Array<string> | undefined;
    private readonly _requestKey: string | undefined;
    private readonly _status: string | undefined;

    constructor(addTags: Array<string> | undefined, assignee: TextChange | undefined, author: Author, disposition: string | undefined, items: Array<TaskTarget>, project: string, reason: string | undefined, removeTags: Array<string> | undefined, requestKey: string | undefined, status: string | undefined) {
        this._addTags = addTags
        this._assignee = assignee
        this._author = author
        this._disposition = disposition
        this._items = items
        this._project = project
        this._reason = reason
        this._removeTags = removeTags
        this._requestKey = requestKey
        this._status = status
    }

    public get addTags(): Array<string> | undefined {
        return this._addTags;
    }
    public get assignee(): TextChange | undefined {
        return this._assignee;
    }
    public get author(): Author {
        return this._author;
    }
    public get disposition(): string | undefined {
        return this._disposition;
    }
    public get items(): Array<TaskTarget> {
        return this._items;
    }
    public get project(): string {
        return this._project;
    }
    public get reason(): string | undefined {
        return this._reason;
    }
    public get removeTags(): Array<string> | undefined {
        return this._removeTags;
    }
    public get requestKey(): string | undefined {
        return this._requestKey;
    }
    public get status(): string | undefined {
        return this._status;
    }

    public toJSON(): Record<string, unknown> {
        return {
            addTags: this._addTags !== undefined ? this._addTags : undefined,
            assignee: this._assignee !== undefined ? this._assignee : undefined,
            author: this._author,
            disposition: this._disposition !== undefined ? this._disposition : undefined,
            items: this._items,
            project: this._project,
            reason: this._reason !== undefined ? this._reason : undefined,
            removeTags: this._removeTags !== undefined ? this._removeTags : undefined,
            requestKey: this._requestKey !== undefined ? this._requestKey : undefined,
            status: this._status !== undefined ? this._status : undefined
        };
    }

    public with(overrides: {addTags?: Array<string> | undefined; assignee?: TextChange | undefined; author?: Author; disposition?: string | undefined; items?: Array<TaskTarget>; project?: string; reason?: string | undefined; removeTags?: Array<string> | undefined; requestKey?: string | undefined; status?: string | undefined}): In {
        return new In(
            'addTags' in overrides ? overrides.addTags! : this._addTags,
            'assignee' in overrides ? overrides.assignee! : this._assignee,
            'author' in overrides ? overrides.author! : this._author,
            'disposition' in overrides ? overrides.disposition! : this._disposition,
            'items' in overrides ? overrides.items! : this._items,
            'project' in overrides ? overrides.project! : this._project,
            'reason' in overrides ? overrides.reason! : this._reason,
            'removeTags' in overrides ? overrides.removeTags! : this._removeTags,
            'requestKey' in overrides ? overrides.requestKey! : this._requestKey,
            'status' in overrides ? overrides.status! : this._status
        );
    }

    public static fromPlain(obj: {addTags: Array<string> | undefined; assignee: TextChange | undefined; author: Author; disposition: string | undefined; items: Array<TaskTarget>; project: string; reason: string | undefined; removeTags: Array<string> | undefined; requestKey: string | undefined; status: string | undefined}): In {
        return new In(
            obj.addTags,
            obj.assignee,
            obj.author,
            obj.disposition,
            obj.items,
            obj.project,
            obj.reason,
            obj.removeTags,
            obj.requestKey,
            obj.status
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
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskUpdateBulk#in'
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
            "addTags": value.addTags === undefined ? null : Array.from(value.addTags),
            "assignee": value.assignee === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.assignee),
            "author": Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "disposition": value.disposition === undefined ? null : value.disposition,
            "items": Array.from(value.items).map(item => TaskTarget_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "project": value.project,
            "reason": value.reason === undefined ? null : value.reason,
            "removeTags": value.removeTags === undefined ? null : Array.from(value.removeTags),
            "requestKey": value.requestKey === undefined ? null : value.requestKey,
            "status": value.status === undefined ? null : value.status,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["addTags"] === undefined || obj["addTags"] === null ? undefined : obj["addTags"] === undefined || obj["addTags"] === null ? undefined : (obj["addTags"] as unknown[]).map(item => item as string),
            obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] === undefined || obj["assignee"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["assignee"]),
            Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] as string,
            (obj["items"] as unknown[]).map(item => TaskTarget_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["project"] as string,
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["removeTags"] === undefined || obj["removeTags"] === null ? undefined : obj["removeTags"] === undefined || obj["removeTags"] === null ? undefined : (obj["removeTags"] as unknown[]).map(item => item as string),
            obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] as string,
            obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] as string,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskUpdateBulk#in'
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
                if (value.addTags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.addTags).length);
                for (const item of value.addTags) {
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
                if (value.assignee === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.assignee, buffer);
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
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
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
                if (value.disposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.disposition);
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
                BinTools.writeI32(buffer, Array.from(value.items).length);
            for (const item of value.items) {
                TaskTarget_UEBACodec.instance.encode(ctx, item, buffer);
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
                if (value.reason === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.reason);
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
                if (value.removeTags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.removeTags).length);
                for (const item of value.removeTags) {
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
                if (value.requestKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.requestKey);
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
                if (value.status === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.status);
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
            if (value.addTags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.addTags).length);
                for (const item of value.addTags) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.assignee === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.assignee, writer);
            }
            Author_UEBACodec.instance.encode(ctx, value.author, writer);
            if (value.disposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.disposition);
            }
            BinTools.writeI32(writer, Array.from(value.items).length);
            for (const item of value.items) {
                TaskTarget_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeString(writer, value.project);
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
            if (value.removeTags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.removeTags).length);
                for (const item of value.removeTags) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.requestKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.requestKey);
            }
            if (value.status === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.status);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 10);
        if (ctx.useIndices && indexCount !== 10) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const addTags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const assignee = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const author = Author_UEBACodec.instance.decode(ctx, reader);
        const disposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const items = Array.from({ length: BinTools.readI32(reader) }, () => TaskTarget_UEBACodec.instance.decode(ctx, reader));
        const project = BinTools.readString(reader);
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const removeTags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const requestKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const status = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new In(
            addTags,
            assignee,
            author,
            disposition,
            items,
            project,
            reason,
            removeTags,
            requestKey,
            status,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskUpdateBulk#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}