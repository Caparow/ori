import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class PassReference implements BaboonGeneratedLatest {
    private readonly _key;
    private readonly _taskId;
    constructor(key: string, taskId: string);
    get key(): string;
    get taskId(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        key?: string;
        taskId?: string;
    }): PassReference;
    static fromPlain(obj: {
        key: string;
        taskId: string;
    }): PassReference;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PassReference";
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
    static jsonCodec(): PassReference_JsonCodec;
    static binCodec(): PassReference_UEBACodec;
}
export declare class PassReference_JsonCodec {
    encode(ctx: BaboonCodecContext, value: PassReference): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): PassReference;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PassReference";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<PassReference_JsonCodec>;
    static get instance(): PassReference_JsonCodec;
}
export declare class PassReference_UEBACodec {
    encode(ctx: BaboonCodecContext, value: PassReference, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): PassReference;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PassReference";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<PassReference_UEBACodec>;
    static get instance(): PassReference_UEBACodec;
}
