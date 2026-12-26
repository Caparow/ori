import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { Author } from '../../Author';
export declare class In implements BaboonGeneratedLatest {
    private readonly _author;
    private readonly _bytesBase64;
    private readonly _file;
    private readonly _filename;
    private readonly _ifRevision;
    private readonly _name;
    private readonly _project;
    private readonly _requestKey;
    private readonly _sha256;
    private readonly _size;
    private readonly _task;
    constructor(author: Author, bytesBase64: string | undefined, file: string | undefined, filename: string | undefined, ifRevision: bigint | undefined, name: string | undefined, project: string, requestKey: string | undefined, sha256: string | undefined, size: bigint | undefined, task: string | undefined);
    get author(): Author;
    get bytesBase64(): string | undefined;
    get file(): string | undefined;
    get filename(): string | undefined;
    get ifRevision(): bigint | undefined;
    get name(): string | undefined;
    get project(): string;
    get requestKey(): string | undefined;
    get sha256(): string | undefined;
    get size(): bigint | undefined;
    get task(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        author?: Author;
        bytesBase64?: string | undefined;
        file?: string | undefined;
        filename?: string | undefined;
        ifRevision?: bigint | undefined;
        name?: string | undefined;
        project?: string;
        requestKey?: string | undefined;
        sha256?: string | undefined;
        size?: bigint | undefined;
        task?: string | undefined;
    }): In;
    static fromPlain(obj: {
        author: Author;
        bytesBase64: string | undefined;
        file: string | undefined;
        filename: string | undefined;
        ifRevision: bigint | undefined;
        name: string | undefined;
        project: string;
        requestKey: string | undefined;
        sha256: string | undefined;
        size: bigint | undefined;
        task: string | undefined;
    }): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactAdd#in";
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
    static jsonCodec(): In_JsonCodec;
    static binCodec(): In_UEBACodec;
}
export declare class In_JsonCodec {
    encode(ctx: BaboonCodecContext, value: In): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactAdd#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_JsonCodec>;
    static get instance(): In_JsonCodec;
}
export declare class In_UEBACodec {
    encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactAdd#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_UEBACodec>;
    static get instance(): In_UEBACodec;
}
