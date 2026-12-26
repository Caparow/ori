import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class ReviewGate implements BaboonGeneratedLatest {
    private readonly _taskId;
    private readonly _project;
    private readonly _title;
    private readonly _lens;
    private readonly _verdict;
    private readonly _revisionReviewed;
    private readonly _openBlockingFindings;
    constructor(taskId: string, project: string | undefined, title: string, lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, openBlockingFindings: bigint);
    get taskId(): string;
    get project(): string | undefined;
    get title(): string;
    get lens(): string | undefined;
    get verdict(): string | undefined;
    get revisionReviewed(): string | undefined;
    get openBlockingFindings(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        taskId?: string;
        project?: string | undefined;
        title?: string;
        lens?: string | undefined;
        verdict?: string | undefined;
        revisionReviewed?: string | undefined;
        openBlockingFindings?: bigint;
    }): ReviewGate;
    static fromPlain(obj: {
        taskId: string;
        project: string | undefined;
        title: string;
        lens: string | undefined;
        verdict: string | undefined;
        revisionReviewed: string | undefined;
        openBlockingFindings: bigint;
    }): ReviewGate;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ReviewGate";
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
    static jsonCodec(): ReviewGate_JsonCodec;
    static binCodec(): ReviewGate_UEBACodec;
}
export declare class ReviewGate_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ReviewGate): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ReviewGate;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ReviewGate";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ReviewGate_JsonCodec>;
    static get instance(): ReviewGate_JsonCodec;
}
export declare class ReviewGate_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ReviewGate, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ReviewGate;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ReviewGate";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ReviewGate_UEBACodec>;
    static get instance(): ReviewGate_UEBACodec;
}
