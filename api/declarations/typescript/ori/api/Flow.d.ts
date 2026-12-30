import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Budget } from './Budget';
import { Continuation } from './Continuation';
import { OpenPass } from './OpenPass';
import { Wait } from './Wait';
export declare class Flow implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _taskId;
    private readonly _state;
    private readonly _revision;
    private readonly _checkpoint;
    private readonly _next;
    private readonly _wait;
    private readonly _outcome;
    private readonly _previousState;
    private readonly _openPasses;
    private readonly _since;
    private readonly _budgetRevision;
    private readonly _budget;
    private readonly _continuations;
    private readonly _flowStartEvent;
    constructor(project: string, taskId: string, state: string, revision: bigint, checkpoint: string | undefined, next: string | undefined, wait: Wait | undefined, outcome: string | undefined, previousState: string | undefined, openPasses: Array<OpenPass>, since: string | undefined, budgetRevision: bigint | undefined, budget: Budget | undefined, continuations: Array<Continuation> | undefined, flowStartEvent: string | undefined);
    get project(): string;
    get taskId(): string;
    get state(): string;
    get revision(): bigint;
    get checkpoint(): string | undefined;
    get next(): string | undefined;
    get wait(): Wait | undefined;
    get outcome(): string | undefined;
    get previousState(): string | undefined;
    get openPasses(): Array<OpenPass>;
    get since(): string | undefined;
    get budgetRevision(): bigint | undefined;
    get budget(): Budget | undefined;
    get continuations(): Array<Continuation> | undefined;
    get flowStartEvent(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        taskId?: string;
        state?: string;
        revision?: bigint;
        checkpoint?: string | undefined;
        next?: string | undefined;
        wait?: Wait | undefined;
        outcome?: string | undefined;
        previousState?: string | undefined;
        openPasses?: Array<OpenPass>;
        since?: string | undefined;
        budgetRevision?: bigint | undefined;
        budget?: Budget | undefined;
        continuations?: Array<Continuation> | undefined;
        flowStartEvent?: string | undefined;
    }): Flow;
    static fromPlain(obj: {
        project: string;
        taskId: string;
        state: string;
        revision: bigint;
        checkpoint: string | undefined;
        next: string | undefined;
        wait: Wait | undefined;
        outcome: string | undefined;
        previousState: string | undefined;
        openPasses: Array<OpenPass>;
        since: string | undefined;
        budgetRevision: bigint | undefined;
        budget: Budget | undefined;
        continuations: Array<Continuation> | undefined;
        flowStartEvent: string | undefined;
    }): Flow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Flow";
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
    static jsonCodec(): Flow_JsonCodec;
    static binCodec(): Flow_UEBACodec;
}
export declare class Flow_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Flow): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Flow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Flow";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Flow_JsonCodec>;
    static get instance(): Flow_JsonCodec;
}
export declare class Flow_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Flow, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Flow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Flow";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Flow_UEBACodec>;
    static get instance(): Flow_UEBACodec;
}
