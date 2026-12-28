import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class TaskTarget implements BaboonGeneratedLatest {
    private readonly _task;
    private readonly _ifRevision;
    constructor(task: string, ifRevision: bigint);
    get task(): string;
    get ifRevision(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        task?: string;
        ifRevision?: bigint;
    }): TaskTarget;
    static fromPlain(obj: {
        task: string;
        ifRevision: bigint;
    }): TaskTarget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskTarget";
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
    static jsonCodec(): TaskTarget_JsonCodec;
    static binCodec(): TaskTarget_UEBACodec;
}
export declare class TaskTarget_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TaskTarget): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TaskTarget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskTarget";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskTarget_JsonCodec>;
    static get instance(): TaskTarget_JsonCodec;
}
export declare class TaskTarget_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TaskTarget, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskTarget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskTarget";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskTarget_UEBACodec>;
    static get instance(): TaskTarget_UEBACodec;
}
