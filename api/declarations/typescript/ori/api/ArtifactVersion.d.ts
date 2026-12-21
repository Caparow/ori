import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Author } from './Author';
export declare class ArtifactVersion implements BaboonGeneratedLatest {
    private readonly _revision;
    private readonly _size;
    private readonly _sha256;
    private readonly _source;
    private readonly _author;
    private readonly _recordedAt;
    constructor(revision: bigint, size: bigint | undefined, sha256: string | undefined, source: string, author: Author | undefined, recordedAt: string | undefined);
    get revision(): bigint;
    get size(): bigint | undefined;
    get sha256(): string | undefined;
    get source(): string;
    get author(): Author | undefined;
    get recordedAt(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        revision?: bigint;
        size?: bigint | undefined;
        sha256?: string | undefined;
        source?: string;
        author?: Author | undefined;
        recordedAt?: string | undefined;
    }): ArtifactVersion;
    static fromPlain(obj: {
        revision: bigint;
        size: bigint | undefined;
        sha256: string | undefined;
        source: string;
        author: Author | undefined;
        recordedAt: string | undefined;
    }): ArtifactVersion;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactVersion";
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
    static jsonCodec(): ArtifactVersion_JsonCodec;
    static binCodec(): ArtifactVersion_UEBACodec;
}
export declare class ArtifactVersion_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ArtifactVersion): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ArtifactVersion;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactVersion";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArtifactVersion_JsonCodec>;
    static get instance(): ArtifactVersion_JsonCodec;
}
export declare class ArtifactVersion_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ArtifactVersion, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArtifactVersion;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactVersion";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArtifactVersion_UEBACodec>;
    static get instance(): ArtifactVersion_UEBACodec;
}
