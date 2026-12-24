import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { FailureDetail } from './FailureDetail';
export declare class Failure implements BaboonGeneratedLatest {
    private readonly _code;
    private readonly _message;
    private readonly _fix;
    private readonly _detail;
    private readonly _cause;
    constructor(code: string, message: string, fix: string, detail: FailureDetail | undefined, cause: string | undefined);
    get code(): string;
    get message(): string;
    get fix(): string;
    get detail(): FailureDetail | undefined;
    get cause(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        code?: string;
        message?: string;
        fix?: string;
        detail?: FailureDetail | undefined;
        cause?: string | undefined;
    }): Failure;
    static fromPlain(obj: {
        code: string;
        message: string;
        fix: string;
        detail: FailureDetail | undefined;
        cause: string | undefined;
    }): Failure;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Failure";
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
    static jsonCodec(): Failure_JsonCodec;
    static binCodec(): Failure_UEBACodec;
}
export declare class Failure_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Failure): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Failure;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Failure";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Failure_JsonCodec>;
    static get instance(): Failure_JsonCodec;
}
export declare class Failure_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Failure, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Failure;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Failure";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Failure_UEBACodec>;
    static get instance(): Failure_UEBACodec;
}
