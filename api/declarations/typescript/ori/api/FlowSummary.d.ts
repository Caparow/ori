import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Budget } from './Budget';
import { TaskRef } from './TaskRef';
import { Wait } from './Wait';
export declare class FlowSummary implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _taskId;
    private readonly _state;
    private readonly _revision;
    private readonly _title;
    private readonly _checkpoint;
    private readonly _wait;
    private readonly _outcome;
    private readonly _budget;
    private readonly _since;
    private readonly _budgetRoot;
    private readonly _taskBlocked;
    private readonly _ancestors;
    private readonly _ancestorsOmitted;
    constructor(project: string | undefined, taskId: string, state: string, revision: bigint, title: string, checkpoint: string | undefined, wait: Wait | undefined, outcome: string | undefined, budget: Budget | undefined, since: string | undefined, budgetRoot: string | undefined, taskBlocked: boolean | undefined, ancestors: Array<TaskRef>, ancestorsOmitted: bigint);
    get project(): string | undefined;
    get taskId(): string;
    get state(): string;
    get revision(): bigint;
    get title(): string;
    get checkpoint(): string | undefined;
    get wait(): Wait | undefined;
    get outcome(): string | undefined;
    get budget(): Budget | undefined;
    get since(): string | undefined;
    get budgetRoot(): string | undefined;
    get taskBlocked(): boolean | undefined;
    get ancestors(): Array<TaskRef>;
    get ancestorsOmitted(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string | undefined;
        taskId?: string;
        state?: string;
        revision?: bigint;
        title?: string;
        checkpoint?: string | undefined;
        wait?: Wait | undefined;
        outcome?: string | undefined;
        budget?: Budget | undefined;
        since?: string | undefined;
        budgetRoot?: string | undefined;
        taskBlocked?: boolean | undefined;
        ancestors?: Array<TaskRef>;
        ancestorsOmitted?: bigint;
    }): FlowSummary;
    static fromPlain(obj: {
        project: string | undefined;
        taskId: string;
        state: string;
        revision: bigint;
        title: string;
        checkpoint: string | undefined;
        wait: Wait | undefined;
        outcome: string | undefined;
        budget: Budget | undefined;
        since: string | undefined;
        budgetRoot: string | undefined;
        taskBlocked: boolean | undefined;
        ancestors: Array<TaskRef>;
        ancestorsOmitted: bigint;
    }): FlowSummary;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#FlowSummary";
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
    static jsonCodec(): FlowSummary_JsonCodec;
    static binCodec(): FlowSummary_UEBACodec;
}
export declare class FlowSummary_JsonCodec {
    encode(ctx: BaboonCodecContext, value: FlowSummary): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): FlowSummary;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#FlowSummary";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<FlowSummary_JsonCodec>;
    static get instance(): FlowSummary_JsonCodec;
}
export declare class FlowSummary_UEBACodec {
    encode(ctx: BaboonCodecContext, value: FlowSummary, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): FlowSummary;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#FlowSummary";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<FlowSummary_UEBACodec>;
    static get instance(): FlowSummary_UEBACodec;
}
