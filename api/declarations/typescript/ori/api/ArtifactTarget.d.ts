import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export declare class ArtifactTarget implements BaboonGeneratedLatest {
    private readonly _task;
    private readonly _name;
    private readonly _ifRevision;
    constructor(task: string | undefined, name: string, ifRevision: bigint);
    get task(): string | undefined;
    get name(): string;
    get ifRevision(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        task?: string | undefined;
        name?: string;
        ifRevision?: bigint;
    }): ArtifactTarget;
    static fromPlain(obj: {
        task: string | undefined;
        name: string;
        ifRevision: bigint;
    }): ArtifactTarget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactTarget";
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
    static jsonCodec(): ArtifactTarget_JsonCodec;
    static binCodec(): ArtifactTarget_UEBACodec;
}
export declare class ArtifactTarget_JsonCodec {
    encode(ctx: BaboonCodecContext, value: ArtifactTarget): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): ArtifactTarget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactTarget";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArtifactTarget_JsonCodec>;
    static get instance(): ArtifactTarget_JsonCodec;
}
export declare class ArtifactTarget_UEBACodec {
    encode(ctx: BaboonCodecContext, value: ArtifactTarget, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArtifactTarget;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#ArtifactTarget";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<ArtifactTarget_UEBACodec>;
    static get instance(): ArtifactTarget_UEBACodec;
}
