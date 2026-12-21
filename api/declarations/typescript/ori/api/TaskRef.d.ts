import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class TaskRef implements BaboonGeneratedLatest {
    private readonly _id;
    private readonly _title;
    constructor(id: string, title: string);
    get id(): string;
    get title(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        id?: string;
        title?: string;
    }): TaskRef;
    static fromPlain(obj: {
        id: string;
        title: string;
    }): TaskRef;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskRef";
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
    static jsonCodec(): TaskRef_JsonCodec;
    static binCodec(): TaskRef_UEBACodec;
}
export declare class TaskRef_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TaskRef): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TaskRef;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskRef";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskRef_JsonCodec>;
    static get instance(): TaskRef_JsonCodec;
}
export declare class TaskRef_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TaskRef, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskRef;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskRef";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskRef_UEBACodec>;
    static get instance(): TaskRef_UEBACodec;
}
