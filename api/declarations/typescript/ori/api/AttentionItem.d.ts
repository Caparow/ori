import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { TaskRef } from './TaskRef';
export declare class AttentionItem implements BaboonGeneratedLatest {
    private readonly _lens;
    private readonly _verdict;
    private readonly _revisionReviewed;
    private readonly _project;
    private readonly _id;
    private readonly _type;
    private readonly _title;
    private readonly _status;
    private readonly _severity;
    private readonly _root;
    private readonly _ancestors;
    private readonly _ancestorsOmitted;
    private readonly _reason;
    private readonly _recordedAt;
    private readonly _flowState;
    private readonly _waitKey;
    constructor(lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, project: string, id: string, type_: string, title: string, status: string, severity: string | undefined, root: TaskRef, ancestors: Array<TaskRef> | undefined, ancestorsOmitted: bigint | undefined, reason: string | undefined, recordedAt: string | undefined, flowState: string | undefined, waitKey: string | undefined);
    get lens(): string | undefined;
    get verdict(): string | undefined;
    get revisionReviewed(): string | undefined;
    get project(): string;
    get id(): string;
    get type_(): string;
    get title(): string;
    get status(): string;
    get severity(): string | undefined;
    get root(): TaskRef;
    get ancestors(): Array<TaskRef> | undefined;
    get ancestorsOmitted(): bigint | undefined;
    get reason(): string | undefined;
    get recordedAt(): string | undefined;
    get flowState(): string | undefined;
    get waitKey(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        lens?: string | undefined;
        verdict?: string | undefined;
        revisionReviewed?: string | undefined;
        project?: string;
        id?: string;
        type?: string;
        title?: string;
        status?: string;
        severity?: string | undefined;
        root?: TaskRef;
        ancestors?: Array<TaskRef> | undefined;
        ancestorsOmitted?: bigint | undefined;
        reason?: string | undefined;
        recordedAt?: string | undefined;
        flowState?: string | undefined;
        waitKey?: string | undefined;
    }): AttentionItem;
    static fromPlain(obj: {
        lens: string | undefined;
        verdict: string | undefined;
        revisionReviewed: string | undefined;
        project: string;
        id: string;
        type: string;
        title: string;
        status: string;
        severity: string | undefined;
        root: TaskRef;
        ancestors: Array<TaskRef> | undefined;
        ancestorsOmitted: bigint | undefined;
        reason: string | undefined;
        recordedAt: string | undefined;
        flowState: string | undefined;
        waitKey: string | undefined;
    }): AttentionItem;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#AttentionItem";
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
    static jsonCodec(): AttentionItem_JsonCodec;
    static binCodec(): AttentionItem_UEBACodec;
}
export declare class AttentionItem_JsonCodec {
    encode(ctx: BaboonCodecContext, value: AttentionItem): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): AttentionItem;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#AttentionItem";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<AttentionItem_JsonCodec>;
    static get instance(): AttentionItem_JsonCodec;
}
export declare class AttentionItem_UEBACodec {
    encode(ctx: BaboonCodecContext, value: AttentionItem, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): AttentionItem;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#AttentionItem";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<AttentionItem_UEBACodec>;
    static get instance(): AttentionItem_UEBACodec;
}
