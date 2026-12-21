import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class Wait implements BaboonGeneratedLatest {
    private readonly _key: string | undefined;
    private readonly _reason: string | undefined;

    constructor(key: string | undefined, reason: string | undefined) {
        this._key = key
        this._reason = reason
    }

    public get key(): string | undefined {
        return this._key;
    }
    public get reason(): string | undefined {
        return this._reason;
    }

    public toJSON(): Record<string, unknown> {
        return {
            key: this._key !== undefined ? this._key : undefined,
            reason: this._reason !== undefined ? this._reason : undefined
        };
    }

    public with(overrides: {key?: string | undefined; reason?: string | undefined}): Wait {
        return new Wait(
            'key' in overrides ? overrides.key! : this._key,
            'reason' in overrides ? overrides.reason! : this._reason
        );
    }

    public static fromPlain(obj: {key: string | undefined; reason: string | undefined}): Wait {
        return new Wait(
            obj.key,
            obj.reason
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Wait.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Wait.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Wait'
    public baboonTypeIdentifier() {
        return Wait.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Wait.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Wait.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Wait.BaboonMinReaderVersions
    }
    public static jsonCodec(): Wait_JsonCodec {
        return Wait_JsonCodec.instance
    }
    public static binCodec(): Wait_UEBACodec {
        return Wait_UEBACodec.instance
    }
}

export class Wait_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Wait): unknown {
        if (this !== Wait_JsonCodec.lazyInstance.value) {
          return Wait_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "key": value.key === undefined ? null : value.key,
            "reason": value.reason === undefined ? null : value.reason,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Wait {
        if (this !== Wait_JsonCodec .lazyInstance.value) {
            return Wait_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Wait (
            obj["key"] === undefined || obj["key"] === null ? undefined : obj["key"] === undefined || obj["key"] === null ? undefined : obj["key"] as string,
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Wait_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Wait_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Wait'
    public baboonTypeIdentifier() {
        return Wait_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Wait_JsonCodec())
    public static get instance(): Wait_JsonCodec {
        return Wait_JsonCodec.lazyInstance.value
    }
}

export class Wait_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Wait, writer: BaboonBinWriter): void {
        if (this !== Wait_UEBACodec.lazyInstance.value) {
            Wait_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.key === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.key);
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
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.key === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.key);
            }
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Wait {
        if (this !== Wait_UEBACodec .lazyInstance.value) {
            return Wait_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const key = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new Wait(
            key,
            reason,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Wait_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Wait_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Wait'
    public baboonTypeIdentifier() {
        return Wait_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Wait_UEBACodec())
    public static get instance(): Wait_UEBACodec {
        return Wait_UEBACodec.lazyInstance.value
    }
}