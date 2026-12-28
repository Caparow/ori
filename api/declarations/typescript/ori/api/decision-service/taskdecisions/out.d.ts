import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
import { DecisionSummary } from '../../DecisionSummary';
import { UnavailableProject } from '../../UnavailableProject';
export declare class Out implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _generation;
    private readonly _items;
    private readonly _unavailable;
    private readonly _nextProject;
    private readonly _nextCursor;
    constructor(project: string | undefined, generation: bigint | undefined, items: Array<DecisionSummary>, unavailable: Array<UnavailableProject>, nextProject: string | undefined, nextCursor: string | undefined);
    get project(): string | undefined;
    get generation(): bigint | undefined;
    get items(): Array<DecisionSummary>;
    get unavailable(): Array<UnavailableProject>;
    get nextProject(): string | undefined;
    get nextCursor(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string | undefined;
        generation?: bigint | undefined;
        items?: Array<DecisionSummary>;
        unavailable?: Array<UnavailableProject>;
        nextProject?: string | undefined;
        nextCursor?: string | undefined;
    }): Out;
    static fromPlain(obj: {
        project: string | undefined;
        generation: bigint | undefined;
        items: Array<DecisionSummary>;
        unavailable: Array<UnavailableProject>;
        nextProject: string | undefined;
        nextCursor: string | undefined;
    }): Out;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/DecisionService/taskDecisions#out";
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
    static readonly BaboonTypeIdentifier = "ori.api/DecisionService/taskDecisions#out";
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
    static readonly BaboonTypeIdentifier = "ori.api/DecisionService/taskDecisions#out";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Out_UEBACodec>;
    static get instance(): Out_UEBACodec;
}
