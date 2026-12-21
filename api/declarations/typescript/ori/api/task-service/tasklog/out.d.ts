import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { Event } from '../../Event';
export declare class Out implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _taskId;
    private readonly _eventId;
    private readonly _revision;
    private readonly _event;
    constructor(project: string, taskId: string, eventId: string, revision: bigint, event: Event);
    get project(): string;
    get taskId(): string;
    get eventId(): string;
    get revision(): bigint;
    get event(): Event;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        taskId?: string;
        eventId?: string;
        revision?: bigint;
        event?: Event;
    }): Out;
    static fromPlain(obj: {
        project: string;
        taskId: string;
        eventId: string;
        revision: bigint;
        event: Event;
    }): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskLog#out";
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
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskLog#out";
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
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskLog#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_UEBACodec>;
    static get instance(): Out_UEBACodec;
}
