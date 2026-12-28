import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class OptionPreview implements BaboonGeneratedLatest {
    private readonly _label: string;
    private readonly _truncated: boolean;

    constructor(label: string, truncated: boolean) {
        this._label = label
        this._truncated = truncated
    }

    public get label(): string {
        return this._label;
    }
    public get truncated(): boolean {
        return this._truncated;
    }

    public toJSON(): Record<string, unknown> {
        return {
            label: this._label,
            truncated: this._truncated
        };
    }

    public with(overrides: {label?: string; truncated?: boolean}): OptionPreview {
        return new OptionPreview(
            'label' in overrides ? overrides.label! : this._label,
            'truncated' in overrides ? overrides.truncated! : this._truncated
        );
    }

    public static fromPlain(obj: {label: string; truncated: boolean}): OptionPreview {
        return new OptionPreview(
            obj.label,
            obj.truncated
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return OptionPreview.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return OptionPreview.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#OptionPreview'
    public baboonTypeIdentifier() {
        return OptionPreview.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return OptionPreview.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return OptionPreview.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return OptionPreview.BaboonMinReaderVersions
    }
    public static jsonCodec(): OptionPreview_JsonCodec {
        return OptionPreview_JsonCodec.instance
    }
    public static binCodec(): OptionPreview_UEBACodec {
        return OptionPreview_UEBACodec.instance
    }
}

export class OptionPreview_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: OptionPreview): unknown {
        if (this !== OptionPreview_JsonCodec.lazyInstance.value) {
          return OptionPreview_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "label": value.label,
            "truncated": value.truncated,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): OptionPreview {
        if (this !== OptionPreview_JsonCodec .lazyInstance.value) {
            return OptionPreview_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new OptionPreview (
            obj["label"] as string,
            obj["truncated"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return OptionPreview_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return OptionPreview_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#OptionPreview'
    public baboonTypeIdentifier() {
        return OptionPreview_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new OptionPreview_JsonCodec())
    public static get instance(): OptionPreview_JsonCodec {
        return OptionPreview_JsonCodec.lazyInstance.value
    }
}

export class OptionPreview_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: OptionPreview, writer: BaboonBinWriter): void {
        if (this !== OptionPreview_UEBACodec.lazyInstance.value) {
            OptionPreview_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.label);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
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
            BinTools.writeString(writer, value.label);
            BinTools.writeBool(writer, value.truncated);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): OptionPreview {
        if (this !== OptionPreview_UEBACodec .lazyInstance.value) {
            return OptionPreview_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const label = BinTools.readString(reader);
        const truncated = BinTools.readBool(reader);
        return new OptionPreview(
            label,
            truncated,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return OptionPreview_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return OptionPreview_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#OptionPreview'
    public baboonTypeIdentifier() {
        return OptionPreview_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new OptionPreview_UEBACodec())
    public static get instance(): OptionPreview_UEBACodec {
        return OptionPreview_UEBACodec.lazyInstance.value
    }
}