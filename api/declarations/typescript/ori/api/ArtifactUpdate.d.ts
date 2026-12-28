import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class ArtifactUpdate implements BaboonGeneratedLatest {
    private readonly _task;
    private readonly _name;
    private readonly _ifRevision;
    private readonly _newName;
    constructor(task: string | undefined, name: string, ifRevision: bigint, newName: string);
    get task(): string | undefined;
    get name(): string;
    get ifRevision(): bigint;
    get newName(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        task?: string | undefined;
        name?: string;
        ifRevision?: bigint;
        newName?: string;
    }): ArtifactUpdate;
    static fromPlain(obj: {
        task: string | undefined;
        name: string;
        ifRevision: bigint;
        newName: string;
    }): ArtifactUpdate;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactUpdate";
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
    static jsonCodec(): ArtifactUpdate_JsonCodec;
    static binCodec(): ArtifactUpdate_UEBACodec;
}
export declare class ArtifactUpdate_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ArtifactUpdate): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ArtifactUpdate;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactUpdate";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArtifactUpdate_JsonCodec>;
    static get instance(): ArtifactUpdate_JsonCodec;
}
export declare class ArtifactUpdate_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ArtifactUpdate, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArtifactUpdate;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactUpdate";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArtifactUpdate_UEBACodec>;
    static get instance(): ArtifactUpdate_UEBACodec;
}
