import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class TextChange implements BaboonGeneratedLatest {
    private readonly _value: string | undefined;

    constructor(value: string | undefined) {
        this._value = value
    }

    public get value(): string | undefined {
        return this._value;
    }

    public toJSON(): Record<string, unknown> {
        return {
            value: this._value !== undefined ? this._value : undefined
        };
    }

    public with(overrides: {value?: string | undefined}): TextChange {
        return new TextChange(
            'value' in overrides ? overrides.value! : this._value
        );
    }

    public static fromPlain(obj: {value: string | undefined}): TextChange {
        return new TextChange(
            obj.value
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TextChange.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TextChange.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TextChange'
    public baboonTypeIdentifier() {
        return TextChange.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TextChange.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TextChange.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TextChange.BaboonMinReaderVersions
    }
    public static jsonCodec(): TextChange_JsonCodec {
        return TextChange_JsonCodec.instance
    }
    public static binCodec(): TextChange_UEBACodec {
        return TextChange_UEBACodec.instance
    }
}

export class TextChange_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TextChange): unknown {
        if (this !== TextChange_JsonCodec.lazyInstance.value) {
          return TextChange_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "value": value.value === undefined ? null : value.value,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TextChange {
        if (this !== TextChange_JsonCodec .lazyInstance.value) {
            return TextChange_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TextChange (
            obj["value"] === undefined || obj["value"] === null ? undefined : obj["value"] === undefined || obj["value"] === null ? undefined : obj["value"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TextChange_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TextChange_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TextChange'
    public baboonTypeIdentifier() {
        return TextChange_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TextChange_JsonCodec())
    public static get instance(): TextChange_JsonCodec {
        return TextChange_JsonCodec.lazyInstance.value
    }
}

export class TextChange_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TextChange, writer: BaboonBinWriter): void {
        if (this !== TextChange_UEBACodec.lazyInstance.value) {
            TextChange_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.value === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.value);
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
            if (value.value === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.value);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TextChange {
        if (this !== TextChange_UEBACodec .lazyInstance.value) {
            return TextChange_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const value = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new TextChange(
            value,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TextChange_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TextChange_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TextChange'
    public baboonTypeIdentifier() {
        return TextChange_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TextChange_UEBACodec())
    public static get instance(): TextChange_UEBACodec {
        return TextChange_UEBACodec.lazyInstance.value
    }
}