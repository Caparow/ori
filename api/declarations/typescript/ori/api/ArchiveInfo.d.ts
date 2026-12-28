import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Author } from './Author';
export declare class ArchiveInfo implements BaboonGeneratedLatest {
    private readonly _previousStatus;
    private readonly _disposition;
    private readonly _author;
    private readonly _recordedAt;
    constructor(previousStatus: string, disposition: string, author: Author | undefined, recordedAt: string | undefined);
    get previousStatus(): string;
    get disposition(): string;
    get author(): Author | undefined;
    get recordedAt(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        previousStatus?: string;
        disposition?: string;
        author?: Author | undefined;
        recordedAt?: string | undefined;
    }): ArchiveInfo;
    static fromPlain(obj: {
        previousStatus: string;
        disposition: string;
        author: Author | undefined;
        recordedAt: string | undefined;
    }): ArchiveInfo;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArchiveInfo";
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
    static jsonCodec(): ArchiveInfo_JsonCodec;
    static binCodec(): ArchiveInfo_UEBACodec;
}
export declare class ArchiveInfo_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ArchiveInfo): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ArchiveInfo;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArchiveInfo";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArchiveInfo_JsonCodec>;
    static get instance(): ArchiveInfo_JsonCodec;
}
export declare class ArchiveInfo_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ArchiveInfo, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArchiveInfo;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArchiveInfo";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArchiveInfo_UEBACodec>;
    static get instance(): ArchiveInfo_UEBACodec;
}
