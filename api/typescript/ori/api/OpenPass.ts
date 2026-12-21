import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class OpenPass implements BaboonGeneratedLatest {
    private readonly _key: string;
    private readonly _round: bigint;
    private readonly _assignment: string;

    constructor(key: string, round: bigint, assignment: string) {
        this._key = key
        this._round = round
        this._assignment = assignment
    }

    public get key(): string {
        return this._key;
    }
    public get round(): bigint {
        return this._round;
    }
    public get assignment(): string {
        return this._assignment;
    }

    public toJSON(): Record<string, unknown> {
        return {
            key: this._key,
            round: this._round,
            assignment: this._assignment
        };
    }

    public with(overrides: {key?: string; round?: bigint; assignment?: string}): OpenPass {
        return new OpenPass(
            'key' in overrides ? overrides.key! : this._key,
            'round' in overrides ? overrides.round! : this._round,
            'assignment' in overrides ? overrides.assignment! : this._assignment
        );
    }

    public static fromPlain(obj: {key: string; round: bigint; assignment: string}): OpenPass {
        return new OpenPass(
            obj.key,
            obj.round,
            obj.assignment
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return OpenPass.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return OpenPass.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#OpenPass'
    public baboonTypeIdentifier() {
        return OpenPass.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return OpenPass.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return OpenPass.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return OpenPass.BaboonMinReaderVersions
    }
    public static jsonCodec(): OpenPass_JsonCodec {
        return OpenPass_JsonCodec.instance
    }
    public static binCodec(): OpenPass_UEBACodec {
        return OpenPass_UEBACodec.instance
    }
}

export class OpenPass_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: OpenPass): unknown {
        if (this !== OpenPass_JsonCodec.lazyInstance.value) {
          return OpenPass_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "key": value.key,
            "round": value.round.toString(),
            "assignment": value.assignment,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): OpenPass {
        if (this !== OpenPass_JsonCodec .lazyInstance.value) {
            return OpenPass_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new OpenPass (
            obj["key"] as string,
            BaboonInt64.read(obj["round"], "i64/u64"),
            obj["assignment"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return OpenPass_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return OpenPass_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#OpenPass'
    public baboonTypeIdentifier() {
        return OpenPass_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new OpenPass_JsonCodec())
    public static get instance(): OpenPass_JsonCodec {
        return OpenPass_JsonCodec.lazyInstance.value
    }
}

export class OpenPass_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: OpenPass, writer: BaboonBinWriter): void {
        if (this !== OpenPass_UEBACodec.lazyInstance.value) {
            OpenPass_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.key);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.round);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.assignment);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.key);
            BinTools.writeI64(writer, value.round);
            BinTools.writeString(writer, value.assignment);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): OpenPass {
        if (this !== OpenPass_UEBACodec .lazyInstance.value) {
            return OpenPass_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const key = BinTools.readString(reader);
        const round = BinTools.readI64(reader);
        const assignment = BinTools.readString(reader);
        return new OpenPass(
            key,
            round,
            assignment,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return OpenPass_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return OpenPass_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#OpenPass'
    public baboonTypeIdentifier() {
        return OpenPass_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new OpenPass_UEBACodec())
    public static get instance(): OpenPass_UEBACodec {
        return OpenPass_UEBACodec.lazyInstance.value
    }
}