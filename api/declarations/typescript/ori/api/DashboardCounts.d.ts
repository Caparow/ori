import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class DashboardCounts implements BaboonGeneratedLatest {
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
    private readonly _projects;
    private readonly _activeProjects;
    private readonly _allTasks;
    private readonly _archivedTasks;
    private readonly _artifacts;
    private readonly _flows;
    constructor(openTasks: bigint, openDecisions: bigint, answeredDecisions: bigint | undefined, allDecisions: bigint | undefined, blocked: bigint, inProgress: bigint, needsInput: bigint, runningFlows: bigint, waitingFlows: bigint | undefined, attention: bigint, states: Record<string, bigint>, projects: bigint, activeProjects: bigint, allTasks: bigint | undefined, archivedTasks: bigint | undefined, artifacts: bigint | undefined, flows: bigint | undefined);
    get openTasks(): bigint;
    get openDecisions(): bigint;
    get answeredDecisions(): bigint | undefined;
    get allDecisions(): bigint | undefined;
    get blocked(): bigint;
    get inProgress(): bigint;
    get needsInput(): bigint;
    get runningFlows(): bigint;
    get waitingFlows(): bigint | undefined;
    get attention(): bigint;
    get states(): Record<string, bigint>;
    get projects(): bigint;
    get activeProjects(): bigint;
    get allTasks(): bigint | undefined;
    get archivedTasks(): bigint | undefined;
    get artifacts(): bigint | undefined;
    get flows(): bigint | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        openTasks?: bigint;
        openDecisions?: bigint;
        answeredDecisions?: bigint | undefined;
        allDecisions?: bigint | undefined;
        blocked?: bigint;
        inProgress?: bigint;
        needsInput?: bigint;
        runningFlows?: bigint;
        waitingFlows?: bigint | undefined;
        attention?: bigint;
        states?: Record<string, bigint>;
        projects?: bigint;
        activeProjects?: bigint;
        allTasks?: bigint | undefined;
        archivedTasks?: bigint | undefined;
        artifacts?: bigint | undefined;
        flows?: bigint | undefined;
    }): DashboardCounts;
    static fromPlain(obj: {
        openTasks: bigint;
        openDecisions: bigint;
        answeredDecisions: bigint | undefined;
        allDecisions: bigint | undefined;
        blocked: bigint;
        inProgress: bigint;
        needsInput: bigint;
        runningFlows: bigint;
        waitingFlows: bigint | undefined;
        attention: bigint;
        states: Record<string, bigint>;
        projects: bigint;
        activeProjects: bigint;
        allTasks: bigint | undefined;
        archivedTasks: bigint | undefined;
        artifacts: bigint | undefined;
        flows: bigint | undefined;
    }): DashboardCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#DashboardCounts";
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
    static jsonCodec(): DashboardCounts_JsonCodec;
    static binCodec(): DashboardCounts_UEBACodec;
}
export declare class DashboardCounts_JsonCodec {
    encode(ctx: BaboonCodecContext, value: DashboardCounts): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): DashboardCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#DashboardCounts";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<DashboardCounts_JsonCodec>;
    static get instance(): DashboardCounts_JsonCodec;
}
export declare class DashboardCounts_UEBACodec {
    encode(ctx: BaboonCodecContext, value: DashboardCounts, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): DashboardCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#DashboardCounts";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<DashboardCounts_UEBACodec>;
    static get instance(): DashboardCounts_UEBACodec;
}
