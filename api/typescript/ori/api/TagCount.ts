import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class TagCount implements BaboonGeneratedLatest {
    private readonly _tag: string;
    private readonly _count: bigint;

    constructor(tag: string, count: bigint) {
        this._tag = tag
        this._count = count
    }

    public get tag(): string {
        return this._tag;
    }
    public get count(): bigint {
        return this._count;
    }

    public toJSON(): Record<string, unknown> {
        return {
            tag: this._tag,
            count: this._count
        };
    }

    public with(overrides: {tag?: string; count?: bigint}): TagCount {
        return new TagCount(
            'tag' in overrides ? overrides.tag! : this._tag,
            'count' in overrides ? overrides.count! : this._count
        );
    }

    public static fromPlain(obj: {tag: string; count: bigint}): TagCount {
        return new TagCount(
            obj.tag,
            obj.count
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TagCount.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TagCount.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TagCount'
    public baboonTypeIdentifier() {
        return TagCount.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TagCount.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TagCount.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TagCount.BaboonMinReaderVersions
    }
    public static jsonCodec(): TagCount_JsonCodec {
        return TagCount_JsonCodec.instance
    }
    public static binCodec(): TagCount_UEBACodec {
        return TagCount_UEBACodec.instance
    }
}

export class TagCount_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TagCount): unknown {
        if (this !== TagCount_JsonCodec.lazyInstance.value) {
          return TagCount_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "tag": value.tag,
            "count": value.count.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TagCount {
        if (this !== TagCount_JsonCodec .lazyInstance.value) {
            return TagCount_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TagCount (
            obj["tag"] as string,
            BaboonInt64.read(obj["count"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TagCount_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TagCount_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TagCount'
    public baboonTypeIdentifier() {
        return TagCount_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TagCount_JsonCodec())
    public static get instance(): TagCount_JsonCodec {
        return TagCount_JsonCodec.lazyInstance.value
    }
}

export class TagCount_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TagCount, writer: BaboonBinWriter): void {
        if (this !== TagCount_UEBACodec.lazyInstance.value) {
            TagCount_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.tag);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.count);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.tag);
            BinTools.writeI64(writer, value.count);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TagCount {
        if (this !== TagCount_UEBACodec .lazyInstance.value) {
            return TagCount_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const tag = BinTools.readString(reader);
        const count = BinTools.readI64(reader);
        return new TagCount(
            tag,
            count,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TagCount_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TagCount_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TagCount'
    public baboonTypeIdentifier() {
        return TagCount_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TagCount_UEBACodec())
    public static get instance(): TagCount_UEBACodec {
        return TagCount_UEBACodec.lazyInstance.value
    }
}