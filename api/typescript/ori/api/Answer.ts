import {type BaboonAdtMemberMeta, type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export type Answer = Answer_Choice | Answer_Literal

export const Answer = {
    BaboonDomainVersion: '1.0.0',
    BaboonDomainIdentifier: 'ori.api',
    BaboonTypeIdentifier: 'ori.api/:#Answer',
    BaboonSameInVersions: ["1.0.0"],
    BaboonForwardReadable: { "1.0.0": "identical" } as { readonly [version: string]: string },
    BaboonMinReaderVersions: { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" } as { readonly [tier: string]: string },
    BaboonAdtTypeIdentifier: 'ori.api/:#Answer',
    jsonCodec(): Answer_JsonCodec {
        return Answer_JsonCodec.instance
    },
    binCodec(): Answer_UEBACodec {
        return Answer_UEBACodec.instance
    }
} as const

export class Answer_Choice implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#Answer]#Choice' as const;
    private readonly _option: bigint;

    constructor(option: bigint) {
        this._option = option
    }

    public get option(): bigint {
        return this._option;
    }

    public toJSON(): Record<string, unknown> {
        return {
            option: this._option
        };
    }

    public with(overrides: {option?: bigint}): Answer_Choice {
        return new Answer_Choice(
            'option' in overrides ? overrides.option! : this._option
        );
    }

    public static fromPlain(obj: {option: bigint}): Answer_Choice {
        return new Answer_Choice(
            obj.option
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Answer_Choice.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Answer_Choice.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#Answer]#Choice'
    public baboonTypeIdentifier() {
        return Answer_Choice.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Answer_Choice.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Answer_Choice.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Answer_Choice.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#Answer'
    public baboonAdtTypeIdentifier() {
        return Answer_Choice.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): Answer_Choice_JsonCodec {
        return Answer_Choice_JsonCodec.instance
    }
    public static binCodec(): Answer_Choice_UEBACodec {
        return Answer_Choice_UEBACodec.instance
    }
}

export class Answer_Choice_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Answer_Choice): unknown {
        if (this !== Answer_Choice_JsonCodec.lazyInstance.value) {
          return Answer_Choice_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "option": value.option.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Answer_Choice {
        if (this !== Answer_Choice_JsonCodec .lazyInstance.value) {
            return Answer_Choice_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Answer_Choice (
            BaboonInt64.read(obj["option"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Answer_Choice_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Answer_Choice_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#Answer]#Choice'
    public baboonTypeIdentifier() {
        return Answer_Choice_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#Answer'
    public baboonAdtTypeIdentifier() {
        return Answer_Choice_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Answer_Choice_JsonCodec())
    public static get instance(): Answer_Choice_JsonCodec {
        return Answer_Choice_JsonCodec.lazyInstance.value
    }
}

export class Answer_Choice_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Answer_Choice, writer: BaboonBinWriter): void {
        if (this !== Answer_Choice_UEBACodec.lazyInstance.value) {
            Answer_Choice_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.option);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.option);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Answer_Choice {
        if (this !== Answer_Choice_UEBACodec .lazyInstance.value) {
            return Answer_Choice_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 0);
        if (ctx.useIndices && indexCount !== 0) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const option = BinTools.readI64(reader);
        return new Answer_Choice(
            option,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Answer_Choice_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Answer_Choice_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#Answer]#Choice'
    public baboonTypeIdentifier() {
        return Answer_Choice_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#Answer'
    public baboonAdtTypeIdentifier() {
        return Answer_Choice_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Answer_Choice_UEBACodec())
    public static get instance(): Answer_Choice_UEBACodec {
        return Answer_Choice_UEBACodec.lazyInstance.value
    }
}

export class Answer_Literal implements BaboonAdtMemberMeta, BaboonGeneratedLatest {
    public readonly $type = 'ori.api/[ori.api/:#Answer]#Literal' as const;
    private readonly _text: string;

    constructor(text: string) {
        this._text = text
    }

    public get text(): string {
        return this._text;
    }

    public toJSON(): Record<string, unknown> {
        return {
            text: this._text
        };
    }

    public with(overrides: {text?: string}): Answer_Literal {
        return new Answer_Literal(
            'text' in overrides ? overrides.text! : this._text
        );
    }

    public static fromPlain(obj: {text: string}): Answer_Literal {
        return new Answer_Literal(
            obj.text
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Answer_Literal.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Answer_Literal.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#Answer]#Literal'
    public baboonTypeIdentifier() {
        return Answer_Literal.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Answer_Literal.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Answer_Literal.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Answer_Literal.BaboonMinReaderVersions
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#Answer'
    public baboonAdtTypeIdentifier() {
        return Answer_Literal.BaboonAdtTypeIdentifier
    }
    
    public static jsonCodec(): Answer_Literal_JsonCodec {
        return Answer_Literal_JsonCodec.instance
    }
    public static binCodec(): Answer_Literal_UEBACodec {
        return Answer_Literal_UEBACodec.instance
    }
}

export class Answer_Literal_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Answer_Literal): unknown {
        if (this !== Answer_Literal_JsonCodec.lazyInstance.value) {
          return Answer_Literal_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "text": value.text,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Answer_Literal {
        if (this !== Answer_Literal_JsonCodec .lazyInstance.value) {
            return Answer_Literal_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Answer_Literal (
            obj["text"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Answer_Literal_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Answer_Literal_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#Answer]#Literal'
    public baboonTypeIdentifier() {
        return Answer_Literal_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#Answer'
    public baboonAdtTypeIdentifier() {
        return Answer_Literal_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Answer_Literal_JsonCodec())
    public static get instance(): Answer_Literal_JsonCodec {
        return Answer_Literal_JsonCodec.lazyInstance.value
    }
}

export class Answer_Literal_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Answer_Literal, writer: BaboonBinWriter): void {
        if (this !== Answer_Literal_UEBACodec.lazyInstance.value) {
            Answer_Literal_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.text);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.text);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Answer_Literal {
        if (this !== Answer_Literal_UEBACodec .lazyInstance.value) {
            return Answer_Literal_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const text = BinTools.readString(reader);
        return new Answer_Literal(
            text,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Answer_Literal_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Answer_Literal_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/[ori.api/:#Answer]#Literal'
    public baboonTypeIdentifier() {
        return Answer_Literal_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#Answer'
    public baboonAdtTypeIdentifier() {
        return Answer_Literal_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Answer_Literal_UEBACodec())
    public static get instance(): Answer_Literal_UEBACodec {
        return Answer_Literal_UEBACodec.lazyInstance.value
    }
}


export class Answer_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Answer): unknown {
        if (this !== Answer_JsonCodec.lazyInstance.value) {
          return Answer_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        if (value instanceof Answer_Choice) {
                return { "Choice": Answer_Choice_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
            if (value instanceof Answer_Literal) {
                return { "Literal": Answer_Literal_JsonCodec.instance.encode(BaboonCodecContext.Default, value) }
            }
        throw new Error("Unhandled ADT branch: " + (value as {constructor?: {name?: string}}).constructor?.name);
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Answer {
        if (this !== Answer_JsonCodec .lazyInstance.value) {
            return Answer_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        const key = Object.keys(obj)[0];
        switch (key) {
            case "Choice": return Answer_Choice_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
                case "Literal": return Answer_Literal_JsonCodec.instance.decode(BaboonCodecContext.Default, obj[key])
            default: throw new Error("Unknown ADT branch: " + key);
        }
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Answer_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Answer_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Answer'
    public baboonTypeIdentifier() {
        return Answer_JsonCodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#Answer'
    public baboonAdtTypeIdentifier() {
        return Answer_JsonCodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Answer_JsonCodec())
    public static get instance(): Answer_JsonCodec {
        return Answer_JsonCodec.lazyInstance.value
    }
}

export class Answer_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Answer, writer: BaboonBinWriter): void {
        if (this !== Answer_UEBACodec.lazyInstance.value) {
            Answer_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (value instanceof Answer_Choice) {
                BinTools.writeByte(writer, 0);
                Answer_Choice_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
            if (value instanceof Answer_Literal) {
                BinTools.writeByte(writer, 1);
                Answer_Literal_UEBACodec.instance.encode(ctx, value, writer);
                return;
            }
        throw new Error("Unhandled ADT branch: " + (value as {constructor?: {name?: string}}).constructor?.name);
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Answer {
        if (this !== Answer_UEBACodec .lazyInstance.value) {
            return Answer_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const tag = BinTools.readByte(reader);
        switch (tag) {
            case 0: return Answer_Choice_UEBACodec.instance.decode(ctx, reader)
                case 1: return Answer_Literal_UEBACodec.instance.decode(ctx, reader)
            default: throw new Error("Unknown ADT branch tag: " + tag);
        }
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Answer_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Answer_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Answer'
    public baboonTypeIdentifier() {
        return Answer_UEBACodec.BaboonTypeIdentifier
    }
    public static readonly BaboonAdtTypeIdentifier = 'ori.api/:#Answer'
    public baboonAdtTypeIdentifier() {
        return Answer_UEBACodec.BaboonAdtTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Answer_UEBACodec())
    public static get instance(): Answer_UEBACodec {
        return Answer_UEBACodec.lazyInstance.value
    }
}