import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { ArtifactVersion } from './ArtifactVersion';
import { Author } from './Author';
export declare class Artifact implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _taskId;
    private readonly _name;
    private readonly _revision;
    private readonly _source;
    private readonly _location;
    private readonly _size;
    private readonly _sha256;
    private readonly _path;
    private readonly _storageKey;
    private readonly _url;
    private readonly _author;
    private readonly _recordedAt;
    private readonly _versionCount;
    private readonly _versions;
    private readonly _more;
    private readonly _retiredRevision;
    constructor(project: string, taskId: string | undefined, name: string, revision: bigint, source: string, location: string, size: bigint | undefined, sha256: string | undefined, path: string, storageKey: string | undefined, url: string | undefined, author: Author | undefined, recordedAt: string | undefined, versionCount: bigint | undefined, versions: Array<ArtifactVersion> | undefined, more: boolean | undefined, retiredRevision: bigint | undefined);
    get project(): string;
    get taskId(): string | undefined;
    get name(): string;
    get revision(): bigint;
    get source(): string;
    get location(): string;
    get size(): bigint | undefined;
    get sha256(): string | undefined;
    get path(): string;
    get storageKey(): string | undefined;
    get url(): string | undefined;
    get author(): Author | undefined;
    get recordedAt(): string | undefined;
    get versionCount(): bigint | undefined;
    get versions(): Array<ArtifactVersion> | undefined;
    get more(): boolean | undefined;
    get retiredRevision(): bigint | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        taskId?: string | undefined;
        name?: string;
        revision?: bigint;
        source?: string;
        location?: string;
        size?: bigint | undefined;
        sha256?: string | undefined;
        path?: string;
        storageKey?: string | undefined;
        url?: string | undefined;
        author?: Author | undefined;
        recordedAt?: string | undefined;
        versionCount?: bigint | undefined;
        versions?: Array<ArtifactVersion> | undefined;
        more?: boolean | undefined;
        retiredRevision?: bigint | undefined;
    }): Artifact;
    static fromPlain(obj: {
        project: string;
        taskId: string | undefined;
        name: string;
        revision: bigint;
        source: string;
        location: string;
        size: bigint | undefined;
        sha256: string | undefined;
        path: string;
        storageKey: string | undefined;
        url: string | undefined;
        author: Author | undefined;
        recordedAt: string | undefined;
        versionCount: bigint | undefined;
        versions: Array<ArtifactVersion> | undefined;
        more: boolean | undefined;
        retiredRevision: bigint | undefined;
    }): Artifact;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Artifact";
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
    static jsonCodec(): Artifact_JsonCodec;
    static binCodec(): Artifact_UEBACodec;
}
export declare class Artifact_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Artifact): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Artifact;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Artifact";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Artifact_JsonCodec>;
    static get instance(): Artifact_JsonCodec;
}
export declare class Artifact_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Artifact, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Artifact;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Artifact";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Artifact_UEBACodec>;
    static get instance(): Artifact_UEBACodec;
}
