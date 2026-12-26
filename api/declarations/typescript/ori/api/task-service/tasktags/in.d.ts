import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
export declare class In implements BaboonGeneratedLatest {
    private readonly _activeOnly;
    private readonly _all;
    private readonly _archived;
    private readonly _excludeDecisions;
    private readonly _project;
    private readonly _view;
    constructor(activeOnly: boolean | undefined, all: boolean | undefined, archived: boolean | undefined, excludeDecisions: boolean | undefined, project: string | undefined, view: string | undefined);
    get activeOnly(): boolean | undefined;
    get all(): boolean | undefined;
    get archived(): boolean | undefined;
    get excludeDecisions(): boolean | undefined;
    get project(): string | undefined;
    get view(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        activeOnly?: boolean | undefined;
        all?: boolean | undefined;
        archived?: boolean | undefined;
        excludeDecisions?: boolean | undefined;
        project?: string | undefined;
        view?: string | undefined;
    }): In;
    static fromPlain(obj: {
        activeOnly: boolean | undefined;
        all: boolean | undefined;
        archived: boolean | undefined;
        excludeDecisions: boolean | undefined;
        project: string | undefined;
        view: string | undefined;
    }): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskTags#in";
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
    static jsonCodec(): In_JsonCodec;
    static binCodec(): In_UEBACodec;
}
export declare class In_JsonCodec {
    encode(ctx: BaboonCodecContext, value: In): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskTags#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_JsonCodec>;
    static get instance(): In_JsonCodec;
}
export declare class In_UEBACodec {
    encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskTags#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_UEBACodec>;
    static get instance(): In_UEBACodec;
}
