import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class TaskCounts implements BaboonGeneratedLatest {
    private readonly _children;
    private readonly _childDone;
    private readonly _childTotal;
    private readonly _decisions;
    private readonly _notes;
    private readonly _logs;
    private readonly _artifacts;
    private readonly _links;
    constructor(children: bigint, childDone: bigint, childTotal: bigint, decisions: bigint, notes: bigint, logs: bigint, artifacts: bigint, links: bigint);
    get children(): bigint;
    get childDone(): bigint;
    get childTotal(): bigint;
    get decisions(): bigint;
    get notes(): bigint;
    get logs(): bigint;
    get artifacts(): bigint;
    get links(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        children?: bigint;
        childDone?: bigint;
        childTotal?: bigint;
        decisions?: bigint;
        notes?: bigint;
        logs?: bigint;
        artifacts?: bigint;
        links?: bigint;
    }): TaskCounts;
    static fromPlain(obj: {
        children: bigint;
        childDone: bigint;
        childTotal: bigint;
        decisions: bigint;
        notes: bigint;
        logs: bigint;
        artifacts: bigint;
        links: bigint;
    }): TaskCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskCounts";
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
    static jsonCodec(): TaskCounts_JsonCodec;
    static binCodec(): TaskCounts_UEBACodec;
}
export declare class TaskCounts_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TaskCounts): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TaskCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskCounts";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskCounts_JsonCodec>;
    static get instance(): TaskCounts_JsonCodec;
}
export declare class TaskCounts_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TaskCounts, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskCounts";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskCounts_UEBACodec>;
    static get instance(): TaskCounts_UEBACodec;
}
