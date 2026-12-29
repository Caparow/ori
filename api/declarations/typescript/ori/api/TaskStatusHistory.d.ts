import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { TaskStatusChange } from './TaskStatusChange';
export declare class TaskStatusHistory implements BaboonGeneratedLatest {
    private readonly _changes;
    private readonly _current;
    private readonly _truncated;
    constructor(changes: Array<TaskStatusChange>, current: boolean, truncated: boolean);
    get changes(): Array<TaskStatusChange>;
    get current(): boolean;
    get truncated(): boolean;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        changes?: Array<TaskStatusChange>;
        current?: boolean;
        truncated?: boolean;
    }): TaskStatusHistory;
    static fromPlain(obj: {
        changes: Array<TaskStatusChange>;
        current: boolean;
        truncated: boolean;
    }): TaskStatusHistory;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskStatusHistory";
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
    static jsonCodec(): TaskStatusHistory_JsonCodec;
    static binCodec(): TaskStatusHistory_UEBACodec;
}
export declare class TaskStatusHistory_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TaskStatusHistory): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TaskStatusHistory;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskStatusHistory";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskStatusHistory_JsonCodec>;
    static get instance(): TaskStatusHistory_JsonCodec;
}
export declare class TaskStatusHistory_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TaskStatusHistory, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskStatusHistory;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskStatusHistory";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskStatusHistory_UEBACodec>;
    static get instance(): TaskStatusHistory_UEBACodec;
}
