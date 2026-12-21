import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class Highlight implements BaboonGeneratedLatest {
    private readonly _startByte: bigint;
    private readonly _endByte: bigint;

    constructor(startByte: bigint, endByte: bigint) {
        this._startByte = startByte
        this._endByte = endByte
    }

    public get startByte(): bigint {
        return this._startByte;
    }
    public get endByte(): bigint {
        return this._endByte;
    }

    public toJSON(): Record<string, unknown> {
        return {
            startByte: this._startByte,
            endByte: this._endByte
        };
    }

    public with(overrides: {startByte?: bigint; endByte?: bigint}): Highlight {
        return new Highlight(
            'startByte' in overrides ? overrides.startByte! : this._startByte,
            'endByte' in overrides ? overrides.endByte! : this._endByte
        );
    }

    public static fromPlain(obj: {startByte: bigint; endByte: bigint}): Highlight {
        return new Highlight(
            obj.startByte,
            obj.endByte
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Highlight.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Highlight.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Highlight'
    public baboonTypeIdentifier() {
        return Highlight.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Highlight.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Highlight.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Highlight.BaboonMinReaderVersions
    }
    public static jsonCodec(): Highlight_JsonCodec {
        return Highlight_JsonCodec.instance
    }
    public static binCodec(): Highlight_UEBACodec {
        return Highlight_UEBACodec.instance
    }
}

export class Highlight_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Highlight): unknown {
        if (this !== Highlight_JsonCodec.lazyInstance.value) {
          return Highlight_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "startByte": value.startByte.toString(),
            "endByte": value.endByte.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Highlight {
        if (this !== Highlight_JsonCodec .lazyInstance.value) {
            return Highlight_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Highlight (
            BaboonInt64.read(obj["startByte"], "i64/u64"),
            BaboonInt64.read(obj["endByte"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Highlight_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Highlight_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Highlight'
    public baboonTypeIdentifier() {
        return Highlight_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Highlight_JsonCodec())
    public static get instance(): Highlight_JsonCodec {
        return Highlight_JsonCodec.lazyInstance.value
    }
}

export class Highlight_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Highlight, writer: BaboonBinWriter): void {
        if (this !== Highlight_UEBACodec.lazyInstance.value) {
            Highlight_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.startByte);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.endByte);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.startByte);
            BinTools.writeI64(writer, value.endByte);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Highlight {
        if (this !== Highlight_UEBACodec .lazyInstance.value) {
            return Highlight_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 0);
        if (ctx.useIndices && indexCount !== 0) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const startByte = BinTools.readI64(reader);
        const endByte = BinTools.readI64(reader);
        return new Highlight(
            startByte,
            endByte,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Highlight_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Highlight_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Highlight'
    public baboonTypeIdentifier() {
        return Highlight_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Highlight_UEBACodec())
    public static get instance(): Highlight_UEBACodec {
        return Highlight_UEBACodec.lazyInstance.value
    }
}