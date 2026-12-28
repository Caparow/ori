import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {LinkPeer, LinkPeer_JsonCodec, LinkPeer_UEBACodec} from './LinkPeer'
import {TaskLink, TaskLink_JsonCodec, TaskLink_UEBACodec} from './TaskLink'

export class ListedLink implements BaboonGeneratedLatest {
    private readonly _edge: TaskLink;
    private readonly _peer: LinkPeer;

    constructor(edge: TaskLink, peer: LinkPeer) {
        this._edge = edge
        this._peer = peer
    }

    public get edge(): TaskLink {
        return this._edge;
    }
    public get peer(): LinkPeer {
        return this._peer;
    }

    public toJSON(): Record<string, unknown> {
        return {
            edge: this._edge,
            peer: this._peer
        };
    }

    public with(overrides: {edge?: TaskLink; peer?: LinkPeer}): ListedLink {
        return new ListedLink(
            'edge' in overrides ? overrides.edge! : this._edge,
            'peer' in overrides ? overrides.peer! : this._peer
        );
    }

    public static fromPlain(obj: {edge: TaskLink; peer: LinkPeer}): ListedLink {
        return new ListedLink(
            obj.edge,
            obj.peer
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ListedLink.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ListedLink.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ListedLink'
    public baboonTypeIdentifier() {
        return ListedLink.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ListedLink.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ListedLink.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ListedLink.BaboonMinReaderVersions
    }
    public static jsonCodec(): ListedLink_JsonCodec {
        return ListedLink_JsonCodec.instance
    }
    public static binCodec(): ListedLink_UEBACodec {
        return ListedLink_UEBACodec.instance
    }
}

export class ListedLink_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ListedLink): unknown {
        if (this !== ListedLink_JsonCodec.lazyInstance.value) {
          return ListedLink_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "edge": TaskLink_JsonCodec.instance.encode(BaboonCodecContext.Default, value.edge),
            "peer": LinkPeer_JsonCodec.instance.encode(BaboonCodecContext.Default, value.peer),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ListedLink {
        if (this !== ListedLink_JsonCodec .lazyInstance.value) {
            return ListedLink_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ListedLink (
            TaskLink_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["edge"]),
            LinkPeer_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["peer"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ListedLink_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ListedLink_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ListedLink'
    public baboonTypeIdentifier() {
        return ListedLink_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ListedLink_JsonCodec())
    public static get instance(): ListedLink_JsonCodec {
        return ListedLink_JsonCodec.lazyInstance.value
    }
}

export class ListedLink_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ListedLink, writer: BaboonBinWriter): void {
        if (this !== ListedLink_UEBACodec.lazyInstance.value) {
            ListedLink_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                TaskLink_UEBACodec.instance.encode(ctx, value.edge, buffer);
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
                LinkPeer_UEBACodec.instance.encode(ctx, value.peer, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            TaskLink_UEBACodec.instance.encode(ctx, value.edge, writer);
            LinkPeer_UEBACodec.instance.encode(ctx, value.peer, writer);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ListedLink {
        if (this !== ListedLink_UEBACodec .lazyInstance.value) {
            return ListedLink_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const edge = TaskLink_UEBACodec.instance.decode(ctx, reader);
        const peer = LinkPeer_UEBACodec.instance.decode(ctx, reader);
        return new ListedLink(
            edge,
            peer,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ListedLink_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ListedLink_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ListedLink'
    public baboonTypeIdentifier() {
        return ListedLink_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ListedLink_UEBACodec())
    public static get instance(): ListedLink_UEBACodec {
        return ListedLink_UEBACodec.lazyInstance.value
    }
}