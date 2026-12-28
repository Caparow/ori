import { type BaboonGeneratedLatest } from '../../../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../../../BaboonSharedRuntime';
export declare class In implements BaboonGeneratedLatest {
    private readonly _all;
    private readonly _attention;
    private readonly _cursor;
    private readonly _limit;
    private readonly _project;
    private readonly _state;
    constructor(all: boolean | undefined, attention: string | undefined, cursor: string | undefined, limit: bigint | undefined, project: string | undefined, state: string | undefined);
    get all(): boolean | undefined;
    get attention(): string | undefined;
    get cursor(): string | undefined;
    get limit(): bigint | undefined;
    get project(): string | undefined;
    get state(): string | undefined;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        all?: boolean | undefined;
        attention?: string | undefined;
        cursor?: string | undefined;
        limit?: bigint | undefined;
        project?: string | undefined;
        state?: string | undefined;
    }): In;
    static fromPlain(obj: {
        all: boolean | undefined;
        attention: string | undefined;
        cursor: string | undefined;
        limit: bigint | undefined;
        project: string | undefined;
        state: string | undefined;
    }): In;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowList#in";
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
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowList#in";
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
    static readonly BaboonTypeIdentifier = "ori.api/FlowService/flowList#in";
    baboonTypeIdentifier(): string;
    static lazyInstance: Lazy<In_UEBACodec>;
    static get instance(): In_UEBACodec;
}
