import { type BaboonAdtMemberMeta, type BaboonGeneratedLatest } from '../../BaboonSharedRuntime';
import { BaboonBinReader, BaboonBinWriter, BaboonCodecContext, Lazy } from '../../BaboonSharedRuntime';
export type Answer = Answer_Choice | Answer_Literal;
export declare const Answer: {
    readonly BaboonDomainVersion: '1.0.0';
    readonly BaboonDomainIdentifier: 'ori.api';
    readonly BaboonTypeIdentifier: 'ori.api/:#Answer';
    readonly BaboonSameInVersions: readonly ["1.0.0"];
    readonly BaboonForwardReadable: {
        readonly [version: string]: string;
    };
    readonly BaboonMinReaderVersions: {
        readonly [tier: string]: string;
    };
    readonly BaboonAdtTypeIdentifier: 'ori.api/:#Answer';
    readonly jsonCodec: () => Answer_JsonCodec;
    readonly binCodec: () => Answer_UEBACodec;
};
export declare class Answer_Choice implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#Answer]#Choice';
    private readonly _option;
    constructor(option: bigint);
    get option(): bigint;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        option?: bigint;
    }): Answer_Choice;
    static fromPlain(obj: {
        option: bigint;
    }): Answer_Choice;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#Answer]#Choice";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#Answer";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): Answer_Choice_JsonCodec;
    static binCodec(): Answer_Choice_UEBACodec;
}
export declare class Answer_Choice_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Answer_Choice): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Answer_Choice;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#Answer]#Choice";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#Answer";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<Answer_Choice_JsonCodec>;
    static get instance(): Answer_Choice_JsonCodec;
}
export declare class Answer_Choice_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Answer_Choice, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Answer_Choice;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#Answer]#Choice";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#Answer";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<Answer_Choice_UEBACodec>;
    static get instance(): Answer_Choice_UEBACodec;
}
export declare class Answer_Literal implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    readonly $type: 'ori.api/[ori.api/:#Answer]#Literal';
    private readonly _text;
    constructor(text: string);
    get text(): string;
    toJSON(): Record<string, unknown>;
    with(overrides: {
        text?: string;
    }): Answer_Literal;
    static fromPlain(obj: {
        text: string;
    }): Answer_Literal;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#Answer]#Literal";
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
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#Answer";
    baboonAdtTypeIdentifier(): string;
    static jsonCodec(): Answer_Literal_JsonCodec;
    static binCodec(): Answer_Literal_UEBACodec;
}
export declare class Answer_Literal_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Answer_Literal): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Answer_Literal;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#Answer]#Literal";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#Answer";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<Answer_Literal_JsonCodec>;
    static get instance(): Answer_Literal_JsonCodec;
}
export declare class Answer_Literal_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Answer_Literal, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Answer_Literal;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/[ori.api/:#Answer]#Literal";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#Answer";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<Answer_Literal_UEBACodec>;
    static get instance(): Answer_Literal_UEBACodec;
}
export declare class Answer_JsonCodec {
    encode(ctx: BaboonCodecContext, value: Answer): unknown;
    decode(ctx: BaboonCodecContext, json: unknown): Answer;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Answer";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#Answer";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<Answer_JsonCodec>;
    static get instance(): Answer_JsonCodec;
}
export declare class Answer_UEBACodec {
    encode(ctx: BaboonCodecContext, value: Answer, writer: BaboonBinWriter): void;
    decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Answer;
    static readonly BaboonDomainVersion = "1.0.0";
    baboonDomainVersion(): string;
    static readonly BaboonDomainIdentifier = "ori.api";
    baboonDomainIdentifier(): string;
    static readonly BaboonTypeIdentifier = "ori.api/:#Answer";
    baboonTypeIdentifier(): string;
    static readonly BaboonAdtTypeIdentifier = "ori.api/:#Answer";
    baboonAdtTypeIdentifier(): string;
    static lazyInstance: Lazy<Answer_UEBACodec>;
    static get instance(): Answer_UEBACodec;
}
