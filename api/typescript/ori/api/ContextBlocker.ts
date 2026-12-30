import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {ListedLink, ListedLink_JsonCodec, ListedLink_UEBACodec} from './ListedLink'

export class ContextBlocker implements BaboonGeneratedLatest {
    private readonly _link: ListedLink;
    private readonly _titleTruncated: boolean;

    constructor(link: ListedLink, titleTruncated: boolean) {
        this._link = link
        this._titleTruncated = titleTruncated
    }

    public get link(): ListedLink {
        return this._link;
    }
    public get titleTruncated(): boolean {
        return this._titleTruncated;
    }

    public toJSON(): Record<string, unknown> {
        return {
            link: this._link,
            titleTruncated: this._titleTruncated
        };
    }

    public with(overrides: {link?: ListedLink; titleTruncated?: boolean}): ContextBlocker {
        return new ContextBlocker(
            'link' in overrides ? overrides.link! : this._link,
            'titleTruncated' in overrides ? overrides.titleTruncated! : this._titleTruncated
        );
    }

    public static fromPlain(obj: {link: ListedLink; titleTruncated: boolean}): ContextBlocker {
        return new ContextBlocker(
            obj.link,
            obj.titleTruncated
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextBlocker.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextBlocker.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextBlocker'
    public baboonTypeIdentifier() {
        return ContextBlocker.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ContextBlocker.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ContextBlocker.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ContextBlocker.BaboonMinReaderVersions
    }
    public static jsonCodec(): ContextBlocker_JsonCodec {
        return ContextBlocker_JsonCodec.instance
    }
    public static binCodec(): ContextBlocker_UEBACodec {
        return ContextBlocker_UEBACodec.instance
    }
}

export class ContextBlocker_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ContextBlocker): unknown {
        if (this !== ContextBlocker_JsonCodec.lazyInstance.value) {
          return ContextBlocker_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "link": ListedLink_JsonCodec.instance.encode(BaboonCodecContext.Default, value.link),
            "titleTruncated": value.titleTruncated,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ContextBlocker {
        if (this !== ContextBlocker_JsonCodec .lazyInstance.value) {
            return ContextBlocker_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ContextBlocker (
            ListedLink_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["link"]),
            obj["titleTruncated"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextBlocker_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextBlocker_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextBlocker'
    public baboonTypeIdentifier() {
        return ContextBlocker_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextBlocker_JsonCodec())
    public static get instance(): ContextBlocker_JsonCodec {
        return ContextBlocker_JsonCodec.lazyInstance.value
    }
}

export class ContextBlocker_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ContextBlocker, writer: BaboonBinWriter): void {
        if (this !== ContextBlocker_UEBACodec.lazyInstance.value) {
            ContextBlocker_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                ListedLink_UEBACodec.instance.encode(ctx, value.link, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.titleTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            ListedLink_UEBACodec.instance.encode(ctx, value.link, writer);
            BinTools.writeBool(writer, value.titleTruncated);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextBlocker {
        if (this !== ContextBlocker_UEBACodec .lazyInstance.value) {
            return ContextBlocker_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const link = ListedLink_UEBACodec.instance.decode(ctx, reader);
        const titleTruncated = BinTools.readBool(reader);
        return new ContextBlocker(
            link,
            titleTruncated,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextBlocker_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextBlocker_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextBlocker'
    public baboonTypeIdentifier() {
        return ContextBlocker_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextBlocker_UEBACodec())
    public static get instance(): ContextBlocker_UEBACodec {
        return ContextBlocker_UEBACodec.lazyInstance.value
    }
}