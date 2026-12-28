import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { LinkPeer } from './LinkPeer';
import { TaskLink } from './TaskLink';
export declare class ListedLink implements BaboonGeneratedLatest {
    private readonly _edge;
    private readonly _peer;
    constructor(edge: TaskLink, peer: LinkPeer);
    get edge(): TaskLink;
    get peer(): LinkPeer;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        edge?: TaskLink;
        peer?: LinkPeer;
    }): ListedLink;
    static fromPlain(obj: {
        edge: TaskLink;
        peer: LinkPeer;
    }): ListedLink;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ListedLink";
    baboonTypeIdentifier(): string;
    static readonly BaboonSameInVersions: string[];
    baboonSameInVersions(): string[];
    static readonly BaboonForwardReadable: {
        readonly [version: string]: string;
    };
    baboonForwardReadable(): {
        readonly [version: string]: string;
    };
    static readonly BaboonMinReaderVersions: {
        readonly [tier: string]: string;
    };
    baboonMinReaderVersions(): {
        readonly [tier: string]: string;
    };
    static jsonCodec(): ListedLink_JsonCodec;
    static binCodec(): ListedLink_UEBACodec;
}
export declare class ListedLink_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ListedLink): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ListedLink;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ListedLink";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ListedLink_JsonCodec>;
    static get instance(): ListedLink_JsonCodec;
}
export declare class ListedLink_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ListedLink, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ListedLink;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ListedLink";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ListedLink_UEBACodec>;
    static get instance(): ListedLink_UEBACodec;
}
