import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class Budget implements BaboonGeneratedLatest {
    private readonly _adopted;
    private readonly _used;
    private readonly _cap;
    private readonly _deadline;
    private readonly _open;
    constructor(adopted: bigint | undefined, used: bigint, cap: bigint | undefined, deadline: string | undefined, open: bigint);
    get adopted(): bigint | undefined;
    get used(): bigint;
    get cap(): bigint | undefined;
    get deadline(): string | undefined;
    get open(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        adopted?: bigint | undefined;
        used?: bigint;
        cap?: bigint | undefined;
        deadline?: string | undefined;
        open?: bigint;
    }): Budget;
    static fromPlain(obj: {
        adopted: bigint | undefined;
        used: bigint;
        cap: bigint | undefined;
        deadline: string | undefined;
        open: bigint;
    }): Budget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Budget";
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
    static jsonCodec(): Budget_JsonCodec;
    static binCodec(): Budget_UEBACodec;
}
export declare class Budget_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Budget): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Budget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Budget";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Budget_JsonCodec>;
    static get instance(): Budget_JsonCodec;
}
export declare class Budget_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Budget, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Budget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Budget";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Budget_UEBACodec>;
    static get instance(): Budget_UEBACodec;
}
