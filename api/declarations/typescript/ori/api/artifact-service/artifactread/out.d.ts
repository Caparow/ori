import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
export declare class Out implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _path;
    private readonly _bytesBase64;
    private readonly _offset;
    private readonly _eof;
    private readonly _nextOffset;
    private readonly _size;
    private readonly _sha256;
    constructor(project: string, path: string, bytesBase64: string, offset: bigint, eof: boolean, nextOffset: bigint, size: bigint, sha256: string);
    get project(): string;
    get path(): string;
    get bytesBase64(): string;
    get offset(): bigint;
    get eof(): boolean;
    get nextOffset(): bigint;
    get size(): bigint;
    get sha256(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        path?: string;
        bytesBase64?: string;
        offset?: bigint;
        eof?: boolean;
        nextOffset?: bigint;
        size?: bigint;
        sha256?: string;
    }): Out;
    static fromPlain(obj: {
        project: string;
        path: string;
        bytesBase64: string;
        offset: bigint;
        eof: boolean;
        nextOffset: bigint;
        size: bigint;
        sha256: string;
    }): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactRead#out";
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
    static jsonCodec(): Out_JsonCodec;
    static binCodec(): Out_UEBACodec;
}
export declare class Out_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Out): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactRead#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_JsonCodec>;
    static get instance(): Out_JsonCodec;
}
export declare class Out_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactRead#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_UEBACodec>;
    static get instance(): Out_UEBACodec;
}
