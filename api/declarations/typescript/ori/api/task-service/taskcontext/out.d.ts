import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { ContextBlocker } from '../../ContextBlocker';
import { ContextDecision } from '../../ContextDecision';
import { ContextEvidence } from '../../ContextEvidence';
import { ContextFinding } from '../../ContextFinding';
import { ContextFlow } from '../../ContextFlow';
import { ContextPass } from '../../ContextPass';
import { ContextTask } from '../../ContextTask';
export declare class Out implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _generation;
    private readonly _task;
    private readonly _flow;
    private readonly _decisions;
    private readonly _blockers;
    private readonly _findings;
    private readonly _openPasses;
    private readonly _evidence;
    private readonly _historyCursor;
    private readonly _nextCursor;
    constructor(project: string, generation: bigint, task: ContextTask, flow: ContextFlow, decisions: Array<ContextDecision>, blockers: Array<ContextBlocker>, findings: Array<ContextFinding>, openPasses: Array<ContextPass>, evidence: Array<ContextEvidence>, historyCursor: string, nextCursor: string | undefined);
    get project(): string;
    get generation(): bigint;
    get task(): ContextTask;
    get flow(): ContextFlow;
    get decisions(): Array<ContextDecision>;
    get blockers(): Array<ContextBlocker>;
    get findings(): Array<ContextFinding>;
    get openPasses(): Array<ContextPass>;
    get evidence(): Array<ContextEvidence>;
    get historyCursor(): string;
    get nextCursor(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        generation?: bigint;
        task?: ContextTask;
        flow?: ContextFlow;
        decisions?: Array<ContextDecision>;
        blockers?: Array<ContextBlocker>;
        findings?: Array<ContextFinding>;
        openPasses?: Array<ContextPass>;
        evidence?: Array<ContextEvidence>;
        historyCursor?: string;
        nextCursor?: string | undefined;
    }): Out;
    static fromPlain(obj: {
        project: string;
        generation: bigint;
        task: ContextTask;
        flow: ContextFlow;
        decisions: Array<ContextDecision>;
        blockers: Array<ContextBlocker>;
        findings: Array<ContextFinding>;
        openPasses: Array<ContextPass>;
        evidence: Array<ContextEvidence>;
        historyCursor: string;
        nextCursor: string | undefined;
    }): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskContext#out";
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
    static jsonCodec(): Out_JsonCodec;
    static binCodec(): Out_UEBACodec;
}
export declare class Out_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Out): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskContext#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_JsonCodec>;
    static get instance(): Out_JsonCodec;
}
export declare class Out_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskContext#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_UEBACodec>;
    static get instance(): Out_UEBACodec;
}
