import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class TaskLink implements BaboonGeneratedLatest {
    private readonly _source;
    private readonly _target;
    private readonly _relation;
    constructor(source: string, target: string, relation: string);
    get source(): string;
    get target(): string;
    get relation(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        source?: string;
        target?: string;
        relation?: string;
    }): TaskLink;
    static fromPlain(obj: {
        source: string;
        target: string;
        relation: string;
    }): TaskLink;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskLink";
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
    static jsonCodec(): TaskLink_JsonCodec;
    static binCodec(): TaskLink_UEBACodec;
}
export declare class TaskLink_JsonCodec {
    encode(ctx: BaboonCodecContext, value: TaskLink): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): TaskLink;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskLink";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskLink_JsonCodec>;
    static get instance(): TaskLink_JsonCodec;
}
export declare class TaskLink_UEBACodec {
    encode(ctx: BaboonCodecContext, value: TaskLink, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskLink;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#TaskLink";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<TaskLink_UEBACodec>;
    static get instance(): TaskLink_UEBACodec;
}
