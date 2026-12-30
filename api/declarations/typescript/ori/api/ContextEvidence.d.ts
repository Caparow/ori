import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class ContextEvidence implements BaboonGeneratedLatest {
    private readonly _taskId;
    private readonly _eventId;
    private readonly _type;
    private readonly _recordedAt;
    private readonly _revision;
    private readonly _text;
    private readonly _evidence;
    private readonly _artifactName;
    private readonly _workingRevision;
    private readonly _lens;
    private readonly _revisionReviewed;
    private readonly _verdict;
    private readonly _truncated;
    constructor(taskId: string, eventId: string, type_: string, recordedAt: string | undefined, revision: bigint | undefined, text: string | undefined, evidence: string | undefined, artifactName: string | undefined, workingRevision: string | undefined, lens: string | undefined, revisionReviewed: string | undefined, verdict: string | undefined, truncated: boolean);
    get taskId(): string;
    get eventId(): string;
    get type_(): string;
    get recordedAt(): string | undefined;
    get revision(): bigint | undefined;
    get text(): string | undefined;
    get evidence(): string | undefined;
    get artifactName(): string | undefined;
    get workingRevision(): string | undefined;
    get lens(): string | undefined;
    get revisionReviewed(): string | undefined;
    get verdict(): string | undefined;
    get truncated(): boolean;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        taskId?: string;
        eventId?: string;
        type?: string;
        recordedAt?: string | undefined;
        revision?: bigint | undefined;
        text?: string | undefined;
        evidence?: string | undefined;
        artifactName?: string | undefined;
        workingRevision?: string | undefined;
        lens?: string | undefined;
        revisionReviewed?: string | undefined;
        verdict?: string | undefined;
        truncated?: boolean;
    }): ContextEvidence;
    static fromPlain(obj: {
        taskId: string;
        eventId: string;
        type: string;
        recordedAt: string | undefined;
        revision: bigint | undefined;
        text: string | undefined;
        evidence: string | undefined;
        artifactName: string | undefined;
        workingRevision: string | undefined;
        lens: string | undefined;
        revisionReviewed: string | undefined;
        verdict: string | undefined;
        truncated: boolean;
    }): ContextEvidence;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextEvidence";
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
    static jsonCodec(): ContextEvidence_JsonCodec;
    static binCodec(): ContextEvidence_UEBACodec;
}
export declare class ContextEvidence_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ContextEvidence): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ContextEvidence;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextEvidence";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextEvidence_JsonCodec>;
    static get instance(): ContextEvidence_JsonCodec;
}
export declare class ContextEvidence_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ContextEvidence, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextEvidence;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextEvidence";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextEvidence_UEBACodec>;
    static get instance(): ContextEvidence_UEBACodec;
}
