import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { Failure } from '../../Failure';
export declare class Err implements BaboonGeneratedLatest {
    private readonly _error;
    constructor(error: Failure);
    get error(): Failure;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        error?: Failure;
    }): Err;
    static fromPlain(obj: {
        error: Failure;
    }): Err;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactUploadStatus#err";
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
    static jsonCodec(): Err_JsonCodec;
    static binCodec(): Err_UEBACodec;
}
export declare class Err_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Err): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Err;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactUploadStatus#err";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Err_JsonCodec>;
    static get instance(): Err_JsonCodec;
}
export declare class Err_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Err, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Err;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactUploadStatus#err";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Err_UEBACodec>;
    static get instance(): Err_UEBACodec;
}
