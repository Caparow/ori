import { type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
import { DatabaseHeader } from './DatabaseHeader';
import { PassReference } from './PassReference';
export declare class FailureDetail implements BaboonGeneratedLatest {
    private readonly _path;
    private readonly _role;
    private readonly _found;
    private readonly _expected;
    private readonly _currentRevision;
    private readonly _changedFields;
    private readonly _passes;
    private readonly _total;
    constructor(path: string | undefined, role: string | undefined, found: DatabaseHeader | undefined, expected: DatabaseHeader | undefined, currentRevision: bigint | undefined, changedFields: Array<string> | undefined, passes: Array<PassReference> | undefined, total: bigint | undefined);
    get path(): string | undefined;
    get role(): string | undefined;
    get found(): DatabaseHeader | undefined;
    get expected(): DatabaseHeader | undefined;
    get currentRevision(): bigint | undefined;
    get changedFields(): Array<string> | undefined;
    get passes(): Array<PassReference> | undefined;
    get total(): bigint | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        path?: string | undefined;
        role?: string | undefined;
        found?: DatabaseHeader | undefined;
        expected?: DatabaseHeader | undefined;
        currentRevision?: bigint | undefined;
        changedFields?: Array<string> | undefined;
        passes?: Array<PassReference> | undefined;
        total?: bigint | undefined;
    }): FailureDetail;
    static fromPlain(obj: {
        path: string | undefined;
        role: string | undefined;
        found: DatabaseHeader | undefined;
        expected: DatabaseHeader | undefined;
        currentRevision: bigint | undefined;
        changedFields: Array<string> | undefined;
        passes: Array<PassReference> | undefined;
        total: bigint | undefined;
    }): FailureDetail;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#FailureDetail";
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
    static jsonCodec(): FailureDetail_JsonCodec;
    static binCodec(): FailureDetail_UEBACodec;
}
export declare class FailureDetail_JsonCodec {
    encode(ctx: BaboonCodecContext, value: FailureDetail): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): FailureDetail;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#FailureDetail";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<FailureDetail_JsonCodec>;
    static get instance(): FailureDetail_JsonCodec;
}
export declare class FailureDetail_UEBACodec {
    encode(ctx: BaboonCodecContext, value: FailureDetail, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): FailureDetail;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#FailureDetail";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<FailureDetail_UEBACodec>;
    static get instance(): FailureDetail_UEBACodec;
}
