import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class BudgetReceipt implements BaboonGeneratedLatest {
    private readonly _taskRevision;
    private readonly _project;
    private readonly _taskId;
    private readonly _key;
    private readonly _receipt;
    private readonly _used;
    private readonly _adopted;
    private readonly _cap;
    private readonly _deadline;
    private readonly _revision;
    constructor(taskRevision: bigint | undefined, project: string, taskId: string, key: string | undefined, receipt: string, used: bigint, adopted: bigint, cap: bigint | undefined, deadline: string | undefined, revision: bigint);
    get taskRevision(): bigint | undefined;
    get project(): string;
    get taskId(): string;
    get key(): string | undefined;
    get receipt(): string;
    get used(): bigint;
    get adopted(): bigint;
    get cap(): bigint | undefined;
    get deadline(): string | undefined;
    get revision(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        taskRevision?: bigint | undefined;
        project?: string;
        taskId?: string;
        key?: string | undefined;
        receipt?: string;
        used?: bigint;
        adopted?: bigint;
        cap?: bigint | undefined;
        deadline?: string | undefined;
        revision?: bigint;
    }): BudgetReceipt;
    static fromPlain(obj: {
        taskRevision: bigint | undefined;
        project: string;
        taskId: string;
        key: string | undefined;
        receipt: string;
        used: bigint;
        adopted: bigint;
        cap: bigint | undefined;
        deadline: string | undefined;
        revision: bigint;
    }): BudgetReceipt;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#BudgetReceipt";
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
    static jsonCodec(): BudgetReceipt_JsonCodec;
    static binCodec(): BudgetReceipt_UEBACodec;
}
export declare class BudgetReceipt_JsonCodec {
    encode(ctx: BaboonCodecContext, value: BudgetReceipt): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): BudgetReceipt;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#BudgetReceipt";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<BudgetReceipt_JsonCodec>;
    static get instance(): BudgetReceipt_JsonCodec;
}
export declare class BudgetReceipt_UEBACodec {
    encode(ctx: BaboonCodecContext, value: BudgetReceipt, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): BudgetReceipt;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#BudgetReceipt";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<BudgetReceipt_UEBACodec>;
    static get instance(): BudgetReceipt_UEBACodec;
}
