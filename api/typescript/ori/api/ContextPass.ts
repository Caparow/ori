import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class ContextPass implements BaboonGeneratedLatest {
    private readonly _round: bigint;
    private readonly _key: string;
    private readonly _keyTruncated: boolean;
    private readonly _assignment: string;
    private readonly _assignmentTruncated: boolean;

    constructor(round: bigint, key: string, keyTruncated: boolean, assignment: string, assignmentTruncated: boolean) {
        this._round = round
        this._key = key
        this._keyTruncated = keyTruncated
        this._assignment = assignment
        this._assignmentTruncated = assignmentTruncated
    }

    public get round(): bigint {
        return this._round;
    }
    public get key(): string {
        return this._key;
    }
    public get keyTruncated(): boolean {
        return this._keyTruncated;
    }
    public get assignment(): string {
        return this._assignment;
    }
    public get assignmentTruncated(): boolean {
        return this._assignmentTruncated;
    }

    public toJSON(): Record<string, unknown> {
        return {
            round: this._round,
            key: this._key,
            keyTruncated: this._keyTruncated,
            assignment: this._assignment,
            assignmentTruncated: this._assignmentTruncated
        };
    }

    public with(overrides: {round?: bigint; key?: string; keyTruncated?: boolean; assignment?: string; assignmentTruncated?: boolean}): ContextPass {
        return new ContextPass(
            'round' in overrides ? overrides.round! : this._round,
            'key' in overrides ? overrides.key! : this._key,
            'keyTruncated' in overrides ? overrides.keyTruncated! : this._keyTruncated,
            'assignment' in overrides ? overrides.assignment! : this._assignment,
            'assignmentTruncated' in overrides ? overrides.assignmentTruncated! : this._assignmentTruncated
        );
    }

    public static fromPlain(obj: {round: bigint; key: string; keyTruncated: boolean; assignment: string; assignmentTruncated: boolean}): ContextPass {
        return new ContextPass(
            obj.round,
            obj.key,
            obj.keyTruncated,
            obj.assignment,
            obj.assignmentTruncated
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextPass.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextPass.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextPass'
    public baboonTypeIdentifier() {
        return ContextPass.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ContextPass.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ContextPass.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ContextPass.BaboonMinReaderVersions
    }
    public static jsonCodec(): ContextPass_JsonCodec {
        return ContextPass_JsonCodec.instance
    }
    public static binCodec(): ContextPass_UEBACodec {
        return ContextPass_UEBACodec.instance
    }
}

export class ContextPass_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ContextPass): unknown {
        if (this !== ContextPass_JsonCodec.lazyInstance.value) {
          return ContextPass_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "round": value.round.toString(),
            "key": value.key,
            "keyTruncated": value.keyTruncated,
            "assignment": value.assignment,
            "assignmentTruncated": value.assignmentTruncated,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ContextPass {
        if (this !== ContextPass_JsonCodec .lazyInstance.value) {
            return ContextPass_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ContextPass (
            BaboonInt64.read(obj["round"], "i64/u64"),
            obj["key"] as string,
            obj["keyTruncated"] as boolean,
            obj["assignment"] as string,
            obj["assignmentTruncated"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextPass_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextPass_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextPass'
    public baboonTypeIdentifier() {
        return ContextPass_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextPass_JsonCodec())
    public static get instance(): ContextPass_JsonCodec {
        return ContextPass_JsonCodec.lazyInstance.value
    }
}

export class ContextPass_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ContextPass, writer: BaboonBinWriter): void {
        if (this !== ContextPass_UEBACodec.lazyInstance.value) {
            ContextPass_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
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
                BinTools.writeString(buffer, value.key);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.keyTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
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
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.assignmentTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.round);
            BinTools.writeString(writer, value.key);
            BinTools.writeBool(writer, value.keyTruncated);
            BinTools.writeString(writer, value.assignment);
            BinTools.writeBool(writer, value.assignmentTruncated);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextPass {
        if (this !== ContextPass_UEBACodec .lazyInstance.value) {
            return ContextPass_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const round = BinTools.readI64(reader);
        const key = BinTools.readString(reader);
        const keyTruncated = BinTools.readBool(reader);
        const assignment = BinTools.readString(reader);
        const assignmentTruncated = BinTools.readBool(reader);
        return new ContextPass(
            round,
            key,
            keyTruncated,
            assignment,
            assignmentTruncated,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextPass_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextPass_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextPass'
    public baboonTypeIdentifier() {
        return ContextPass_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextPass_UEBACodec())
    public static get instance(): ContextPass_UEBACodec {
        return ContextPass_UEBACodec.lazyInstance.value
    }
}