import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Failure } from './Failure';
export declare class ProjectSummary implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _key;
    private readonly _defaultKey;
    private readonly _lastActivityAt;
    private readonly _error;
    private readonly _openTasks;
    private readonly _openDecisions;
    private readonly _answeredDecisions;
    private readonly _allDecisions;
    private readonly _blocked;
    private readonly _inProgress;
    private readonly _needsInput;
    private readonly _runningFlows;
    private readonly _waitingFlows;
    private readonly _attention;
    private readonly _states;
    private readonly _flowStates;
    constructor(project: string, key: string | undefined, defaultKey: string | undefined, lastActivityAt: string | undefined, error: Failure | undefined, openTasks: bigint | undefined, openDecisions: bigint | undefined, answeredDecisions: bigint | undefined, allDecisions: bigint | undefined, blocked: bigint | undefined, inProgress: bigint | undefined, needsInput: bigint | undefined, runningFlows: bigint | undefined, waitingFlows: bigint | undefined, attention: bigint | undefined, states: Record<string, bigint> | undefined, flowStates: Record<string, bigint> | undefined);
    get project(): string;
    get key(): string | undefined;
    get defaultKey(): string | undefined;
    get lastActivityAt(): string | undefined;
    get error(): Failure | undefined;
    get openTasks(): bigint | undefined;
    get openDecisions(): bigint | undefined;
    get answeredDecisions(): bigint | undefined;
    get allDecisions(): bigint | undefined;
    get blocked(): bigint | undefined;
    get inProgress(): bigint | undefined;
    get needsInput(): bigint | undefined;
    get runningFlows(): bigint | undefined;
    get waitingFlows(): bigint | undefined;
    get attention(): bigint | undefined;
    get states(): Record<string, bigint> | undefined;
    get flowStates(): Record<string, bigint> | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        key?: string | undefined;
        defaultKey?: string | undefined;
        lastActivityAt?: string | undefined;
        error?: Failure | undefined;
        openTasks?: bigint | undefined;
        openDecisions?: bigint | undefined;
        answeredDecisions?: bigint | undefined;
        allDecisions?: bigint | undefined;
        blocked?: bigint | undefined;
        inProgress?: bigint | undefined;
        needsInput?: bigint | undefined;
        runningFlows?: bigint | undefined;
        waitingFlows?: bigint | undefined;
        attention?: bigint | undefined;
        states?: Record<string, bigint> | undefined;
        flowStates?: Record<string, bigint> | undefined;
    }): ProjectSummary;
    static fromPlain(obj: {
        project: string;
        key: string | undefined;
        defaultKey: string | undefined;
        lastActivityAt: string | undefined;
        error: Failure | undefined;
        openTasks: bigint | undefined;
        openDecisions: bigint | undefined;
        answeredDecisions: bigint | undefined;
        allDecisions: bigint | undefined;
        blocked: bigint | undefined;
        inProgress: bigint | undefined;
        needsInput: bigint | undefined;
        runningFlows: bigint | undefined;
        waitingFlows: bigint | undefined;
        attention: bigint | undefined;
        states: Record<string, bigint> | undefined;
        flowStates: Record<string, bigint> | undefined;
    }): ProjectSummary;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ProjectSummary";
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
    static jsonCodec(): ProjectSummary_JsonCodec;
    static binCodec(): ProjectSummary_UEBACodec;
}
export declare class ProjectSummary_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ProjectSummary): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ProjectSummary;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ProjectSummary";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ProjectSummary_JsonCodec>;
    static get instance(): ProjectSummary_JsonCodec;
}
export declare class ProjectSummary_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ProjectSummary, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ProjectSummary;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ProjectSummary";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ProjectSummary_UEBACodec>;
    static get instance(): ProjectSummary_UEBACodec;
}
