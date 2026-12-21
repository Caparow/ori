import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class UploadStatusInfo implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _upload;
    private readonly _nextOffset;
    private readonly _maxChunkBytes;
    private readonly _revision;
    constructor(project: string, upload: string, nextOffset: bigint, maxChunkBytes: bigint, revision: bigint | undefined);
    get project(): string;
    get upload(): string;
    get nextOffset(): bigint;
    get maxChunkBytes(): bigint;
    get revision(): bigint | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        upload?: string;
        nextOffset?: bigint;
        maxChunkBytes?: bigint;
        revision?: bigint | undefined;
    }): UploadStatusInfo;
    static fromPlain(obj: {
        project: string;
        upload: string;
        nextOffset: bigint;
        maxChunkBytes: bigint;
        revision: bigint | undefined;
    }): UploadStatusInfo;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UploadStatusInfo";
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
    static jsonCodec(): UploadStatusInfo_JsonCodec;
    static binCodec(): UploadStatusInfo_UEBACodec;
}
export declare class UploadStatusInfo_JsonCodec {
    encode(ctx: BaboonCodecContext, value: UploadStatusInfo): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): UploadStatusInfo;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UploadStatusInfo";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<UploadStatusInfo_JsonCodec>;
    static get instance(): UploadStatusInfo_JsonCodec;
}
export declare class UploadStatusInfo_UEBACodec {
    encode(ctx: BaboonCodecContext, value: UploadStatusInfo, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): UploadStatusInfo;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UploadStatusInfo";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<UploadStatusInfo_UEBACodec>;
    static get instance(): UploadStatusInfo_UEBACodec;
}
