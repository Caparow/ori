import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class LinkPeer implements BaboonGeneratedLatest {
    private readonly _id;
    private readonly _title;
    private readonly _type;
    private readonly _status;
    private readonly _disposition;
    private readonly _resolution;
    private readonly _archived;
    private readonly _ancestorHistorical;
    constructor(id: string, title: string, type_: string, status: string, disposition: string | undefined, resolution: string | undefined, archived: boolean, ancestorHistorical: boolean);
    get id(): string;
    get title(): string;
    get type_(): string;
    get status(): string;
    get disposition(): string | undefined;
    get resolution(): string | undefined;
    get archived(): boolean;
    get ancestorHistorical(): boolean;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        id?: string;
        title?: string;
        type?: string;
        status?: string;
        disposition?: string | undefined;
        resolution?: string | undefined;
        archived?: boolean;
        ancestorHistorical?: boolean;
    }): LinkPeer;
    static fromPlain(obj: {
        id: string;
        title: string;
        type: string;
        status: string;
        disposition: string | undefined;
        resolution: string | undefined;
        archived: boolean;
        ancestorHistorical: boolean;
    }): LinkPeer;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#LinkPeer";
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
    static jsonCodec(): LinkPeer_JsonCodec;
    static binCodec(): LinkPeer_UEBACodec;
}
export declare class LinkPeer_JsonCodec {
    encode(ctx: BaboonCodecContext, value: LinkPeer): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): LinkPeer;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#LinkPeer";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<LinkPeer_JsonCodec>;
    static get instance(): LinkPeer_JsonCodec;
}
export declare class LinkPeer_UEBACodec {
    encode(ctx: BaboonCodecContext, value: LinkPeer, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): LinkPeer;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#LinkPeer";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<LinkPeer_UEBACodec>;
    static get instance(): LinkPeer_UEBACodec;
}
