import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class Move implements BaboonGeneratedLatest {
    private readonly _sourceProject;
    private readonly _sourceId;
    private readonly _destinationProject;
    private readonly _destinationId;
    constructor(sourceProject: string, sourceId: string, destinationProject: string, destinationId: string);
    get sourceProject(): string;
    get sourceId(): string;
    get destinationProject(): string;
    get destinationId(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        sourceProject?: string;
        sourceId?: string;
        destinationProject?: string;
        destinationId?: string;
    }): Move;
    static fromPlain(obj: {
        sourceProject: string;
        sourceId: string;
        destinationProject: string;
        destinationId: string;
    }): Move;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Move";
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
    static jsonCodec(): Move_JsonCodec;
    static binCodec(): Move_UEBACodec;
}
export declare class Move_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Move): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Move;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Move";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Move_JsonCodec>;
    static get instance(): Move_JsonCodec;
}
export declare class Move_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Move, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Move;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Move";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<Move_UEBACodec>;
    static get instance(): Move_UEBACodec;
}
