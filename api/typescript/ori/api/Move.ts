import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class Move implements BaboonGeneratedLatest {
    private readonly _sourceProject: string;
    private readonly _sourceId: string;
    private readonly _destinationProject: string;
    private readonly _destinationId: string;

    constructor(sourceProject: string, sourceId: string, destinationProject: string, destinationId: string) {
        this._sourceProject = sourceProject
        this._sourceId = sourceId
        this._destinationProject = destinationProject
        this._destinationId = destinationId
    }

    public get sourceProject(): string {
        return this._sourceProject;
    }
    public get sourceId(): string {
        return this._sourceId;
    }
    public get destinationProject(): string {
        return this._destinationProject;
    }
    public get destinationId(): string {
        return this._destinationId;
    }

    public toJSON(): Record<string, unknown> {
        return {
            sourceProject: this._sourceProject,
            sourceId: this._sourceId,
            destinationProject: this._destinationProject,
            destinationId: this._destinationId
        };
    }

    public with(overrides: {sourceProject?: string; sourceId?: string; destinationProject?: string; destinationId?: string}): Move {
        return new Move(
            'sourceProject' in overrides ? overrides.sourceProject! : this._sourceProject,
            'sourceId' in overrides ? overrides.sourceId! : this._sourceId,
            'destinationProject' in overrides ? overrides.destinationProject! : this._destinationProject,
            'destinationId' in overrides ? overrides.destinationId! : this._destinationId
        );
    }

    public static fromPlain(obj: {sourceProject: string; sourceId: string; destinationProject: string; destinationId: string}): Move {
        return new Move(
            obj.sourceProject,
            obj.sourceId,
            obj.destinationProject,
            obj.destinationId
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Move.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Move.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Move'
    public baboonTypeIdentifier() {
        return Move.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Move.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Move.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Move.BaboonMinReaderVersions
    }
    public static jsonCodec(): Move_JsonCodec {
        return Move_JsonCodec.instance
    }
    public static binCodec(): Move_UEBACodec {
        return Move_UEBACodec.instance
    }
}

export class Move_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Move): unknown {
        if (this !== Move_JsonCodec.lazyInstance.value) {
          return Move_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "sourceProject": value.sourceProject,
            "sourceId": value.sourceId,
            "destinationProject": value.destinationProject,
            "destinationId": value.destinationId,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Move {
        if (this !== Move_JsonCodec .lazyInstance.value) {
            return Move_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Move (
            obj["sourceProject"] as string,
            obj["sourceId"] as string,
            obj["destinationProject"] as string,
            obj["destinationId"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Move_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Move_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Move'
    public baboonTypeIdentifier() {
        return Move_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Move_JsonCodec())
    public static get instance(): Move_JsonCodec {
        return Move_JsonCodec.lazyInstance.value
    }
}

export class Move_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Move, writer: BaboonBinWriter): void {
        if (this !== Move_UEBACodec.lazyInstance.value) {
            Move_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.sourceProject);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.sourceId);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.destinationProject);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.destinationId);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.sourceProject);
            BinTools.writeString(writer, value.sourceId);
            BinTools.writeString(writer, value.destinationProject);
            BinTools.writeString(writer, value.destinationId);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Move {
        if (this !== Move_UEBACodec .lazyInstance.value) {
            return Move_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 4);
        if (ctx.useIndices && indexCount !== 4) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const sourceProject = BinTools.readString(reader);
        const sourceId = BinTools.readString(reader);
        const destinationProject = BinTools.readString(reader);
        const destinationId = BinTools.readString(reader);
        return new Move(
            sourceProject,
            sourceId,
            destinationProject,
            destinationId,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Move_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Move_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Move'
    public baboonTypeIdentifier() {
        return Move_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Move_UEBACodec())
    public static get instance(): Move_UEBACodec {
        return Move_UEBACodec.lazyInstance.value
    }
}