import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class PassReference implements BaboonGeneratedLatest {
    private readonly _key: string;
    private readonly _taskId: string;

    constructor(key: string, taskId: string) {
        this._key = key
        this._taskId = taskId
    }

    public get key(): string {
        return this._key;
    }
    public get taskId(): string {
        return this._taskId;
    }

    public toJSON(): Record<string, unknown> {
        return {
            key: this._key,
            taskId: this._taskId
        };
    }

    public with(overrides: {key?: string; taskId?: string}): PassReference {
        return new PassReference(
            'key' in overrides ? overrides.key! : this._key,
            'taskId' in overrides ? overrides.taskId! : this._taskId
        );
    }

    public static fromPlain(obj: {key: string; taskId: string}): PassReference {
        return new PassReference(
            obj.key,
            obj.taskId
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PassReference.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PassReference.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PassReference'
    public baboonTypeIdentifier() {
        return PassReference.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return PassReference.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return PassReference.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return PassReference.BaboonMinReaderVersions
    }
    public static jsonCodec(): PassReference_JsonCodec {
        return PassReference_JsonCodec.instance
    }
    public static binCodec(): PassReference_UEBACodec {
        return PassReference_UEBACodec.instance
    }
}

export class PassReference_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: PassReference): unknown {
        if (this !== PassReference_JsonCodec.lazyInstance.value) {
          return PassReference_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "key": value.key,
            "taskId": value.taskId,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): PassReference {
        if (this !== PassReference_JsonCodec .lazyInstance.value) {
            return PassReference_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new PassReference (
            obj["key"] as string,
            obj["taskId"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PassReference_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PassReference_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PassReference'
    public baboonTypeIdentifier() {
        return PassReference_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new PassReference_JsonCodec())
    public static get instance(): PassReference_JsonCodec {
        return PassReference_JsonCodec.lazyInstance.value
    }
}

export class PassReference_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: PassReference, writer: BaboonBinWriter): void {
        if (this !== PassReference_UEBACodec.lazyInstance.value) {
            PassReference_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.key);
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
                BinTools.writeString(buffer, value.taskId);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.key);
            BinTools.writeString(writer, value.taskId);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): PassReference {
        if (this !== PassReference_UEBACodec .lazyInstance.value) {
            return PassReference_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const key = BinTools.readString(reader);
        const taskId = BinTools.readString(reader);
        return new PassReference(
            key,
            taskId,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PassReference_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PassReference_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PassReference'
    public baboonTypeIdentifier() {
        return PassReference_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new PassReference_UEBACodec())
    public static get instance(): PassReference_UEBACodec {
        return PassReference_UEBACodec.lazyInstance.value
    }
}