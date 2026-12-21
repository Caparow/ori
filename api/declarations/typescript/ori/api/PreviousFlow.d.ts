import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { OpenPass } from './OpenPass';
import { Wait } from './Wait';
export declare class PreviousFlow implements BaboonGeneratedLatest {
    private readonly _address;
    private readonly _state;
    private readonly _revision;
    private readonly _checkpoint;
    private readonly _next;
    private readonly _wait;
    private readonly _outcome;
    private readonly _previousState;
    private readonly _openPasses;
    constructor(address: string | undefined, state: string, revision: bigint, checkpoint: string | undefined, next: string | undefined, wait: Wait | undefined, outcome: string | undefined, previousState: string | undefined, openPasses: Array<OpenPass> | undefined);
    get address(): string | undefined;
    get state(): string;
    get revision(): bigint;
    get checkpoint(): string | undefined;
    get next(): string | undefined;
    get wait(): Wait | undefined;
    get outcome(): string | undefined;
    get previousState(): string | undefined;
    get openPasses(): Array<OpenPass> | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        address?: string | undefined;
        state?: string;
        revision?: bigint;
        checkpoint?: string | undefined;
        next?: string | undefined;
        wait?: Wait | undefined;
        outcome?: string | undefined;
        previousState?: string | undefined;
        openPasses?: Array<OpenPass> | undefined;
    }): PreviousFlow;
    static fromPlain(obj: {
        address: string | undefined;
        state: string;
        revision: bigint;
        checkpoint: string | undefined;
        next: string | undefined;
        wait: Wait | undefined;
        outcome: string | undefined;
        previousState: string | undefined;
        openPasses: Array<OpenPass> | undefined;
    }): PreviousFlow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PreviousFlow";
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
    static jsonCodec(): PreviousFlow_JsonCodec;
    static binCodec(): PreviousFlow_UEBACodec;
}
export declare class PreviousFlow_JsonCodec {
    encode(ctx: BaboonCodecContext, value: PreviousFlow): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): PreviousFlow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PreviousFlow";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<PreviousFlow_JsonCodec>;
    static get instance(): PreviousFlow_JsonCodec;
}
export declare class PreviousFlow_UEBACodec {
    encode(ctx: BaboonCodecContext, value: PreviousFlow, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): PreviousFlow;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#PreviousFlow";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<PreviousFlow_UEBACodec>;
    static get instance(): PreviousFlow_UEBACodec;
}
