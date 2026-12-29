import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {TaskStatusChange, TaskStatusChange_JsonCodec, TaskStatusChange_UEBACodec} from './TaskStatusChange'

export class TaskStatusHistory implements BaboonGeneratedLatest {
    private readonly _changes: Array<TaskStatusChange>;
    private readonly _current: boolean;
    private readonly _truncated: boolean;

    constructor(changes: Array<TaskStatusChange>, current: boolean, truncated: boolean) {
        this._changes = changes
        this._current = current
        this._truncated = truncated
    }

    public get changes(): Array<TaskStatusChange> {
        return this._changes;
    }
    public get current(): boolean {
        return this._current;
    }
    public get truncated(): boolean {
        return this._truncated;
    }

    public toJSON(): Record<string, unknown> {
        return {
            changes: this._changes,
            current: this._current,
            truncated: this._truncated
        };
    }

    public with(overrides: {changes?: Array<TaskStatusChange>; current?: boolean; truncated?: boolean}): TaskStatusHistory {
        return new TaskStatusHistory(
            'changes' in overrides ? overrides.changes! : this._changes,
            'current' in overrides ? overrides.current! : this._current,
            'truncated' in overrides ? overrides.truncated! : this._truncated
        );
    }

    public static fromPlain(obj: {changes: Array<TaskStatusChange>; current: boolean; truncated: boolean}): TaskStatusHistory {
        return new TaskStatusHistory(
            obj.changes,
            obj.current,
            obj.truncated
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskStatusHistory.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskStatusHistory.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskStatusHistory'
    public baboonTypeIdentifier() {
        return TaskStatusHistory.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskStatusHistory.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskStatusHistory.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskStatusHistory.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskStatusHistory_JsonCodec {
        return TaskStatusHistory_JsonCodec.instance
    }
    public static binCodec(): TaskStatusHistory_UEBACodec {
        return TaskStatusHistory_UEBACodec.instance
    }
}

export class TaskStatusHistory_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskStatusHistory): unknown {
        if (this !== TaskStatusHistory_JsonCodec.lazyInstance.value) {
          return TaskStatusHistory_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "changes": Array.from(value.changes).map(item => TaskStatusChange_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "current": value.current,
            "truncated": value.truncated,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskStatusHistory {
        if (this !== TaskStatusHistory_JsonCodec .lazyInstance.value) {
            return TaskStatusHistory_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskStatusHistory (
            (obj["changes"] as unknown[]).map(item => TaskStatusChange_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["current"] as boolean,
            obj["truncated"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskStatusHistory_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskStatusHistory_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskStatusHistory'
    public baboonTypeIdentifier() {
        return TaskStatusHistory_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskStatusHistory_JsonCodec())
    public static get instance(): TaskStatusHistory_JsonCodec {
        return TaskStatusHistory_JsonCodec.lazyInstance.value
    }
}

export class TaskStatusHistory_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskStatusHistory, writer: BaboonBinWriter): void {
        if (this !== TaskStatusHistory_UEBACodec.lazyInstance.value) {
            TaskStatusHistory_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.changes).length);
            for (const item of value.changes) {
                TaskStatusChange_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.current);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.truncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI32(writer, Array.from(value.changes).length);
            for (const item of value.changes) {
                TaskStatusChange_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeBool(writer, value.current);
            BinTools.writeBool(writer, value.truncated);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskStatusHistory {
        if (this !== TaskStatusHistory_UEBACodec .lazyInstance.value) {
            return TaskStatusHistory_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const changes = Array.from({ length: BinTools.readI32(reader) }, () => TaskStatusChange_UEBACodec.instance.decode(ctx, reader));
        const current = BinTools.readBool(reader);
        const truncated = BinTools.readBool(reader);
        return new TaskStatusHistory(
            changes,
            current,
            truncated,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskStatusHistory_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskStatusHistory_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskStatusHistory'
    public baboonTypeIdentifier() {
        return TaskStatusHistory_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskStatusHistory_UEBACodec())
    public static get instance(): TaskStatusHistory_UEBACodec {
        return TaskStatusHistory_UEBACodec.lazyInstance.value
    }
}