import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { ListedLink } from './ListedLink';
export declare class ContextBlocker implements BaboonGeneratedLatest {
    private readonly _link;
    private readonly _titleTruncated;
    constructor(link: ListedLink, titleTruncated: boolean);
    get link(): ListedLink;
    get titleTruncated(): boolean;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        link?: ListedLink;
        titleTruncated?: boolean;
    }): ContextBlocker;
    static fromPlain(obj: {
        link: ListedLink;
        titleTruncated: boolean;
    }): ContextBlocker;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextBlocker";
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
    static jsonCodec(): ContextBlocker_JsonCodec;
    static binCodec(): ContextBlocker_UEBACodec;
}
export declare class ContextBlocker_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ContextBlocker): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ContextBlocker;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextBlocker";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextBlocker_JsonCodec>;
    static get instance(): ContextBlocker_JsonCodec;
}
export declare class ContextBlocker_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ContextBlocker, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextBlocker;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextBlocker";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextBlocker_UEBACodec>;
    static get instance(): ContextBlocker_UEBACodec;
}
