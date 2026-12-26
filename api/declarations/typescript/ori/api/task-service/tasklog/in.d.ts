import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { Author } from '../../Author';
export declare class In implements BaboonGeneratedLatest {
    private readonly _lens;
    private readonly _verdict;
    private readonly _revisionReviewed;
    private readonly _artifact;
    private readonly _artifactOwner;
    private readonly _artifactRevision;
    private readonly _author;
    private readonly _evidence;
    private readonly _ifRevision;
    private readonly _project;
    private readonly _requestKey;
    private readonly _task;
    private readonly _text;
    private readonly _workingRevision;
    constructor(lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, artifact: string | undefined, artifactOwner: string | undefined, artifactRevision: bigint | undefined, author: Author, evidence: string | undefined, ifRevision: bigint | undefined, project: string, requestKey: string | undefined, task: string, text: string, workingRevision: string | undefined);
    get lens(): string | undefined;
    get verdict(): string | undefined;
    get revisionReviewed(): string | undefined;
    get artifact(): string | undefined;
    get artifactOwner(): string | undefined;
    get artifactRevision(): bigint | undefined;
    get author(): Author;
    get evidence(): string | undefined;
    get ifRevision(): bigint | undefined;
    get project(): string;
    get requestKey(): string | undefined;
    get task(): string;
    get text(): string;
    get workingRevision(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        lens?: string | undefined;
        verdict?: string | undefined;
        revisionReviewed?: string | undefined;
        artifact?: string | undefined;
        artifactOwner?: string | undefined;
        artifactRevision?: bigint | undefined;
        author?: Author;
        evidence?: string | undefined;
        ifRevision?: bigint | undefined;
        project?: string;
        requestKey?: string | undefined;
        task?: string;
        text?: string;
        workingRevision?: string | undefined;
    }): In;
    static fromPlain(obj: {
        lens: string | undefined;
        verdict: string | undefined;
        revisionReviewed: string | undefined;
        artifact: string | undefined;
        artifactOwner: string | undefined;
        artifactRevision: bigint | undefined;
        author: Author;
        evidence: string | undefined;
        ifRevision: bigint | undefined;
        project: string;
        requestKey: string | undefined;
        task: string;
        text: string;
        workingRevision: string | undefined;
    }): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskLog#in";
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
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskLog#in";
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
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskLog#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_UEBACodec>;
    static get instance(): In_UEBACodec;
}
