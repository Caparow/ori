import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class BranchCounts implements BaboonGeneratedLatest {
    private readonly _tasks;
    private readonly _openDecisions;
    private readonly _artifacts;
    private readonly _decisions;
    constructor(tasks: bigint, openDecisions: bigint, artifacts: bigint, decisions: bigint);
    get tasks(): bigint;
    get openDecisions(): bigint;
    get artifacts(): bigint;
    get decisions(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        tasks?: bigint;
        openDecisions?: bigint;
        artifacts?: bigint;
        decisions?: bigint;
    }): BranchCounts;
    static fromPlain(obj: {
        tasks: bigint;
        openDecisions: bigint;
        artifacts: bigint;
        decisions: bigint;
    }): BranchCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#BranchCounts";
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
    static jsonCodec(): BranchCounts_JsonCodec;
    static binCodec(): BranchCounts_UEBACodec;
}
export declare class BranchCounts_JsonCodec {
    encode(ctx: BaboonCodecContext, value: BranchCounts): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): BranchCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#BranchCounts";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<BranchCounts_JsonCodec>;
    static get instance(): BranchCounts_JsonCodec;
}
export declare class BranchCounts_UEBACodec {
    encode(ctx: BaboonCodecContext, value: BranchCounts, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): BranchCounts;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#BranchCounts";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<BranchCounts_UEBACodec>;
    static get instance(): BranchCounts_UEBACodec;
}
