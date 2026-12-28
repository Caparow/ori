import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class TaskTarget implements BaboonGeneratedLatest {
    private readonly _task: string;
    private readonly _ifRevision: bigint;

    constructor(task: string, ifRevision: bigint) {
        this._task = task
        this._ifRevision = ifRevision
    }

    public get task(): string {
        return this._task;
    }
    public get ifRevision(): bigint {
        return this._ifRevision;
    }

    public toJSON(): Record<string, unknown> {
        return {
            task: this._task,
            ifRevision: this._ifRevision
        };
    }

    public with(overrides: {task?: string; ifRevision?: bigint}): TaskTarget {
        return new TaskTarget(
            'task' in overrides ? overrides.task! : this._task,
            'ifRevision' in overrides ? overrides.ifRevision! : this._ifRevision
        );
    }

    public static fromPlain(obj: {task: string; ifRevision: bigint}): TaskTarget {
        return new TaskTarget(
            obj.task,
            obj.ifRevision
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskTarget.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskTarget.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskTarget'
    public baboonTypeIdentifier() {
        return TaskTarget.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskTarget.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskTarget.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskTarget.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskTarget_JsonCodec {
        return TaskTarget_JsonCodec.instance
    }
    public static binCodec(): TaskTarget_UEBACodec {
        return TaskTarget_UEBACodec.instance
    }
}

export class TaskTarget_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskTarget): unknown {
        if (this !== TaskTarget_JsonCodec.lazyInstance.value) {
          return TaskTarget_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "task": value.task,
            "ifRevision": value.ifRevision.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskTarget {
        if (this !== TaskTarget_JsonCodec .lazyInstance.value) {
            return TaskTarget_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskTarget (
            obj["task"] as string,
            BaboonInt64.read(obj["ifRevision"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskTarget_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskTarget_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskTarget'
    public baboonTypeIdentifier() {
        return TaskTarget_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskTarget_JsonCodec())
    public static get instance(): TaskTarget_JsonCodec {
        return TaskTarget_JsonCodec.lazyInstance.value
    }
}

export class TaskTarget_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskTarget, writer: BaboonBinWriter): void {
        if (this !== TaskTarget_UEBACodec.lazyInstance.value) {
            TaskTarget_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.task);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.ifRevision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.task);
            BinTools.writeI64(writer, value.ifRevision);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskTarget {
        if (this !== TaskTarget_UEBACodec .lazyInstance.value) {
            return TaskTarget_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const task = BinTools.readString(reader);
        const ifRevision = BinTools.readI64(reader);
        return new TaskTarget(
            task,
            ifRevision,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskTarget_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskTarget_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskTarget'
    public baboonTypeIdentifier() {
        return TaskTarget_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskTarget_UEBACodec())
    public static get instance(): TaskTarget_UEBACodec {
        return TaskTarget_UEBACodec.lazyInstance.value
    }
}