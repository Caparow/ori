import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
export declare class In implements BaboonGeneratedLatest {
    private readonly _cursor;
    private readonly _limit;
    private readonly _name;
    private readonly _project;
    private readonly _revision;
    private readonly _task;
    private readonly _versions;
    constructor(cursor: string | undefined, limit: bigint | undefined, name: string, project: string, revision: bigint | undefined, task: string | undefined, versions: boolean | undefined);
    get cursor(): string | undefined;
    get limit(): bigint | undefined;
    get name(): string;
    get project(): string;
    get revision(): bigint | undefined;
    get task(): string | undefined;
    get versions(): boolean | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        cursor?: string | undefined;
        limit?: bigint | undefined;
        name?: string;
        project?: string;
        revision?: bigint | undefined;
        task?: string | undefined;
        versions?: boolean | undefined;
    }): In;
    static fromPlain(obj: {
        cursor: string | undefined;
        limit: bigint | undefined;
        name: string;
        project: string;
        revision: bigint | undefined;
        task: string | undefined;
        versions: boolean | undefined;
    }): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactShow#in";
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
    static jsonCodec(): In_JsonCodec;
    static binCodec(): In_UEBACodec;
}
export declare class In_JsonCodec {
    encode(ctx: BaboonCodecContext, value: In): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactShow#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_JsonCodec>;
    static get instance(): In_JsonCodec;
}
export declare class In_UEBACodec {
    encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/ArtifactService/artifactShow#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_UEBACodec>;
    static get instance(): In_UEBACodec;
}
