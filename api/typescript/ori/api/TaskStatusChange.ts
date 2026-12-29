import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class TaskStatusChange implements BaboonGeneratedLatest {
    private readonly _status: string;
    private readonly _recordedAt: string | undefined;

    constructor(status: string, recordedAt: string | undefined) {
        this._status = status
        this._recordedAt = recordedAt
    }

    public get status(): string {
        return this._status;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }

    public toJSON(): Record<string, unknown> {
        return {
            status: this._status,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined
        };
    }

    public with(overrides: {status?: string; recordedAt?: string | undefined}): TaskStatusChange {
        return new TaskStatusChange(
            'status' in overrides ? overrides.status! : this._status,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt
        );
    }

    public static fromPlain(obj: {status: string; recordedAt: string | undefined}): TaskStatusChange {
        return new TaskStatusChange(
            obj.status,
            obj.recordedAt
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskStatusChange.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskStatusChange.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskStatusChange'
    public baboonTypeIdentifier() {
        return TaskStatusChange.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskStatusChange.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskStatusChange.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskStatusChange.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskStatusChange_JsonCodec {
        return TaskStatusChange_JsonCodec.instance
    }
    public static binCodec(): TaskStatusChange_UEBACodec {
        return TaskStatusChange_UEBACodec.instance
    }
}

export class TaskStatusChange_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskStatusChange): unknown {
        if (this !== TaskStatusChange_JsonCodec.lazyInstance.value) {
          return TaskStatusChange_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "status": value.status,
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskStatusChange {
        if (this !== TaskStatusChange_JsonCodec .lazyInstance.value) {
            return TaskStatusChange_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskStatusChange (
            obj["status"] as string,
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskStatusChange_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskStatusChange_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskStatusChange'
    public baboonTypeIdentifier() {
        return TaskStatusChange_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskStatusChange_JsonCodec())
    public static get instance(): TaskStatusChange_JsonCodec {
        return TaskStatusChange_JsonCodec.lazyInstance.value
    }
}

export class TaskStatusChange_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskStatusChange, writer: BaboonBinWriter): void {
        if (this !== TaskStatusChange_UEBACodec.lazyInstance.value) {
            TaskStatusChange_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.status);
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
                if (value.recordedAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.recordedAt);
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
            BinTools.writeString(writer, value.status);
            if (value.recordedAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.recordedAt);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskStatusChange {
        if (this !== TaskStatusChange_UEBACodec .lazyInstance.value) {
            return TaskStatusChange_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const status = BinTools.readString(reader);
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new TaskStatusChange(
            status,
            recordedAt,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskStatusChange_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskStatusChange_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskStatusChange'
    public baboonTypeIdentifier() {
        return TaskStatusChange_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskStatusChange_UEBACodec())
    public static get instance(): TaskStatusChange_UEBACodec {
        return TaskStatusChange_UEBACodec.lazyInstance.value
    }
}