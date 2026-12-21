import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Failure } from './Failure';
import { UnavailableSource } from './UnavailableSource';
export declare class Coverage implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _state;
    private readonly _partial;
    private readonly _unavailableCount;
    private readonly _pendingFiles;
    private readonly _error;
    private readonly _semanticPending;
    private readonly _semanticReady;
    private readonly _semanticError;
    private readonly _generation;
    private readonly _indexedGeneration;
    private readonly _seq;
    private readonly _target;
    private readonly _states;
    private readonly _unavailableSources;
    constructor(project: string, state: string, partial: boolean, unavailableCount: bigint, pendingFiles: bigint, error: Failure | undefined, semanticPending: bigint | undefined, semanticReady: boolean | undefined, semanticError: string | undefined, generation: bigint | undefined, indexedGeneration: bigint | undefined, seq: bigint | undefined, target: bigint | undefined, states: Record<string, bigint> | undefined, unavailableSources: Array<UnavailableSource> | undefined);
    get project(): string;
    get state(): string;
    get partial(): boolean;
    get unavailableCount(): bigint;
    get pendingFiles(): bigint;
    get error(): Failure | undefined;
    get semanticPending(): bigint | undefined;
    get semanticReady(): boolean | undefined;
    get semanticError(): string | undefined;
    get generation(): bigint | undefined;
    get indexedGeneration(): bigint | undefined;
    get seq(): bigint | undefined;
    get target(): bigint | undefined;
    get states(): Record<string, bigint> | undefined;
    get unavailableSources(): Array<UnavailableSource> | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        state?: string;
        partial?: boolean;
        unavailableCount?: bigint;
        pendingFiles?: bigint;
        error?: Failure | undefined;
        semanticPending?: bigint | undefined;
        semanticReady?: boolean | undefined;
        semanticError?: string | undefined;
        generation?: bigint | undefined;
        indexedGeneration?: bigint | undefined;
        seq?: bigint | undefined;
        target?: bigint | undefined;
        states?: Record<string, bigint> | undefined;
        unavailableSources?: Array<UnavailableSource> | undefined;
    }): Coverage;
    static fromPlain(obj: {
        project: string;
        state: string;
        partial: boolean;
        unavailableCount: bigint;
        pendingFiles: bigint;
        error: Failure | undefined;
        semanticPending: bigint | undefined;
        semanticReady: boolean | undefined;
        semanticError: string | undefined;
        generation: bigint | undefined;
        indexedGeneration: bigint | undefined;
        seq: bigint | undefined;
        target: bigint | undefined;
        states: Record<string, bigint> | undefined;
        unavailableSources: Array<UnavailableSource> | undefined;
    }): Coverage;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Coverage";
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
    static jsonCodec(): Coverage_JsonCodec;
    static binCodec(): Coverage_UEBACodec;
}
export declare class Coverage_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Coverage): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Coverage;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Coverage";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Coverage_JsonCodec>;
    static get instance(): Coverage_JsonCodec;
}
export declare class Coverage_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Coverage, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Coverage;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Coverage";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Coverage_UEBACodec>;
    static get instance(): Coverage_UEBACodec;
}
