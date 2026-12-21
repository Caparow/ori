import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
export declare class Out implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _taskId;
    private readonly _text;
    private readonly _eof;
    private readonly _nextCursor;
    private readonly _offset;
    private readonly _total;
    constructor(project: string | undefined, taskId: string | undefined, text: string, eof: boolean, nextCursor: string | undefined, offset: bigint | undefined, total: bigint | undefined);
    get project(): string | undefined;
    get taskId(): string | undefined;
    get text(): string;
    get eof(): boolean;
    get nextCursor(): string | undefined;
    get offset(): bigint | undefined;
    get total(): bigint | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string | undefined;
        taskId?: string | undefined;
        text?: string;
        eof?: boolean;
        nextCursor?: string | undefined;
        offset?: bigint | undefined;
        total?: bigint | undefined;
    }): Out;
    static fromPlain(obj: {
        project: string | undefined;
        taskId: string | undefined;
        text: string;
        eof: boolean;
        nextCursor: string | undefined;
        offset: bigint | undefined;
        total: bigint | undefined;
    }): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskRead#out";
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
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskRead#out";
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
    static readonly BaboonTypeIdentifier = "ori.api/TaskService/taskRead#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_UEBACodec>;
    static get instance(): Out_UEBACodec;
}
