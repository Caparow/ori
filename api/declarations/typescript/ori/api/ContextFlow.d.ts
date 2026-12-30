import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Budget } from './Budget';
import { Continuation } from './Continuation';
import { Wait } from './Wait';
export declare class ContextFlow implements BaboonGeneratedLatest {
    private readonly _state;
    private readonly _revision;
    private readonly _since;
    private readonly _wait;
    private readonly _checkpoint;
    private readonly _next;
    private readonly _outcome;
    private readonly _budgetRoot;
    private readonly _budgetRevision;
    private readonly _budget;
    private readonly _continuations;
    constructor(state: string, revision: bigint, since: string | undefined, wait: Wait | undefined, checkpoint: string | undefined, next: string | undefined, outcome: string | undefined, budgetRoot: string, budgetRevision: bigint, budget: Budget | undefined, continuations: Array<Continuation> | undefined);
    get state(): string;
    get revision(): bigint;
    get since(): string | undefined;
    get wait(): Wait | undefined;
    get checkpoint(): string | undefined;
    get next(): string | undefined;
    get outcome(): string | undefined;
    get budgetRoot(): string;
    get budgetRevision(): bigint;
    get budget(): Budget | undefined;
    get continuations(): Array<Continuation> | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        state?: string;
        revision?: bigint;
        since?: string | undefined;
        wait?: Wait | undefined;
        checkpoint?: string | undefined;
        next?: string | undefined;
        outcome?: string | undefined;
        budgetRoot?: string;
        budgetRevision?: bigint;
        budget?: Budget | undefined;
        continuations?: Array<Continuation> | undefined;
    }): ContextFlow;
    static fromPlain(obj: {
        state: string;
        revision: bigint;
        since: string | undefined;
        wait: Wait | undefined;
        checkpoint: string | undefined;
        next: string | undefined;
        outcome: string | undefined;
        budgetRoot: string;
        budgetRevision: bigint;
        budget: Budget | undefined;
        continuations: Array<Continuation> | undefined;
    }): ContextFlow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextFlow";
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
    static jsonCodec(): ContextFlow_JsonCodec;
    static binCodec(): ContextFlow_UEBACodec;
}
export declare class ContextFlow_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ContextFlow): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ContextFlow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextFlow";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextFlow_JsonCodec>;
    static get instance(): ContextFlow_JsonCodec;
}
export declare class ContextFlow_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ContextFlow, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextFlow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ContextFlow";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ContextFlow_UEBACodec>;
    static get instance(): ContextFlow_UEBACodec;
}
