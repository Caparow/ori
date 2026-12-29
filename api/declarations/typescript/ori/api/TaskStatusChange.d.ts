import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class TaskStatusChange implements BaboonGeneratedLatest {
    private readonly _status;
    private readonly _recordedAt;
    constructor(status: string, recordedAt: string | undefined);
    get status(): string;
    get recordedAt(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        status?: string;
        recordedAt?: string | undefined;
    }): TaskStatusChange;
    static fromPlain(obj: {
        status: string;
        recordedAt: string | undefined;
    }): TaskStatusChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskStatusChange";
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
    static jsonCodec(): TaskStatusChange_JsonCodec;
    static binCodec(): TaskStatusChange_UEBACodec;
}
export declare class TaskStatusChange_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TaskStatusChange): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TaskStatusChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskStatusChange";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskStatusChange_JsonCodec>;
    static get instance(): TaskStatusChange_JsonCodec;
}
export declare class TaskStatusChange_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TaskStatusChange, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskStatusChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskStatusChange";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskStatusChange_UEBACodec>;
    static get instance(): TaskStatusChange_UEBACodec;
}
