import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class ArtifactChange implements BaboonGeneratedLatest {
    private readonly _name;
    private readonly _previousRevision;
    private readonly _revision;
    constructor(name: string, previousRevision: bigint | undefined, revision: bigint | undefined);
    get name(): string;
    get previousRevision(): bigint | undefined;
    get revision(): bigint | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        name?: string;
        previousRevision?: bigint | undefined;
        revision?: bigint | undefined;
    }): ArtifactChange;
    static fromPlain(obj: {
        name: string;
        previousRevision: bigint | undefined;
        revision: bigint | undefined;
    }): ArtifactChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactChange";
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
    static jsonCodec(): ArtifactChange_JsonCodec;
    static binCodec(): ArtifactChange_UEBACodec;
}
export declare class ArtifactChange_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ArtifactChange): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ArtifactChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactChange";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArtifactChange_JsonCodec>;
    static get instance(): ArtifactChange_JsonCodec;
}
export declare class ArtifactChange_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ArtifactChange, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArtifactChange;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactChange";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArtifactChange_UEBACodec>;
    static get instance(): ArtifactChange_UEBACodec;
}
