import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { Failure } from './Failure';
export declare class UnavailableProject implements BaboonGeneratedLatest {
    private readonly _project;
    private readonly _error;
    constructor(project: string, error: Failure);
    get project(): string;
    get error(): Failure;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        project?: string;
        error?: Failure;
    }): UnavailableProject;
    static fromPlain(obj: {
        project: string;
        error: Failure;
    }): UnavailableProject;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UnavailableProject";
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
    static jsonCodec(): UnavailableProject_JsonCodec;
    static binCodec(): UnavailableProject_UEBACodec;
}
export declare class UnavailableProject_JsonCodec {
    encode(ctx: BaboonCodecContext, value: UnavailableProject): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): UnavailableProject;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UnavailableProject";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<UnavailableProject_JsonCodec>;
    static get instance(): UnavailableProject_JsonCodec;
}
export declare class UnavailableProject_UEBACodec {
    encode(ctx: BaboonCodecContext, value: UnavailableProject, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): UnavailableProject;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#UnavailableProject";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<UnavailableProject_UEBACodec>;
    static get instance(): UnavailableProject_UEBACodec;
}
