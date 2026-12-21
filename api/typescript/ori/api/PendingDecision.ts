import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'

export class PendingDecision implements BaboonGeneratedLatest {
    private readonly _id: string;
    private readonly _title: string;
    private readonly _asker: Author | undefined;
    private readonly _createdAt: string | undefined;

    constructor(id: string, title: string, asker: Author | undefined, createdAt: string | undefined) {
        this._id = id
        this._title = title
        this._asker = asker
        this._createdAt = createdAt
    }

    public get id(): string {
        return this._id;
    }
    public get title(): string {
        return this._title;
    }
    public get asker(): Author | undefined {
        return this._asker;
    }
    public get createdAt(): string | undefined {
        return this._createdAt;
    }

    public toJSON(): Record<string, unknown> {
        return {
            id: this._id,
            title: this._title,
            asker: this._asker !== undefined ? this._asker : undefined,
            createdAt: this._createdAt !== undefined ? this._createdAt : undefined
        };
    }

    public with(overrides: {id?: string; title?: string; asker?: Author | undefined; createdAt?: string | undefined}): PendingDecision {
        return new PendingDecision(
            'id' in overrides ? overrides.id! : this._id,
            'title' in overrides ? overrides.title! : this._title,
            'asker' in overrides ? overrides.asker! : this._asker,
            'createdAt' in overrides ? overrides.createdAt! : this._createdAt
        );
    }

    public static fromPlain(obj: {id: string; title: string; asker: Author | undefined; createdAt: string | undefined}): PendingDecision {
        return new PendingDecision(
            obj.id,
            obj.title,
            obj.asker,
            obj.createdAt
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PendingDecision.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PendingDecision.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PendingDecision'
    public baboonTypeIdentifier() {
        return PendingDecision.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return PendingDecision.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return PendingDecision.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return PendingDecision.BaboonMinReaderVersions
    }
    public static jsonCodec(): PendingDecision_JsonCodec {
        return PendingDecision_JsonCodec.instance
    }
    public static binCodec(): PendingDecision_UEBACodec {
        return PendingDecision_UEBACodec.instance
    }
}

export class PendingDecision_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: PendingDecision): unknown {
        if (this !== PendingDecision_JsonCodec.lazyInstance.value) {
          return PendingDecision_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "id": value.id,
            "title": value.title,
            "asker": value.asker === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.asker),
            "createdAt": value.createdAt === undefined ? null : value.createdAt,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): PendingDecision {
        if (this !== PendingDecision_JsonCodec .lazyInstance.value) {
            return PendingDecision_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new PendingDecision (
            obj["id"] as string,
            obj["title"] as string,
            obj["asker"] === undefined || obj["asker"] === null ? undefined : obj["asker"] === undefined || obj["asker"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["asker"]),
            obj["createdAt"] === undefined || obj["createdAt"] === null ? undefined : obj["createdAt"] === undefined || obj["createdAt"] === null ? undefined : obj["createdAt"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PendingDecision_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PendingDecision_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PendingDecision'
    public baboonTypeIdentifier() {
        return PendingDecision_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new PendingDecision_JsonCodec())
    public static get instance(): PendingDecision_JsonCodec {
        return PendingDecision_JsonCodec.lazyInstance.value
    }
}

export class PendingDecision_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: PendingDecision, writer: BaboonBinWriter): void {
        if (this !== PendingDecision_UEBACodec.lazyInstance.value) {
            PendingDecision_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.id);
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
                BinTools.writeString(buffer, value.title);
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
                if (value.asker === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Author_UEBACodec.instance.encode(ctx, value.asker, buffer);
            }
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
                if (value.createdAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.createdAt);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.id);
            BinTools.writeString(writer, value.title);
            if (value.asker === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.asker, writer);
            }
            if (value.createdAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.createdAt);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): PendingDecision {
        if (this !== PendingDecision_UEBACodec .lazyInstance.value) {
            return PendingDecision_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 4);
        if (ctx.useIndices && indexCount !== 4) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const id = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        const asker = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const createdAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new PendingDecision(
            id,
            title,
            asker,
            createdAt,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return PendingDecision_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return PendingDecision_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#PendingDecision'
    public baboonTypeIdentifier() {
        return PendingDecision_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new PendingDecision_UEBACodec())
    public static get instance(): PendingDecision_UEBACodec {
        return PendingDecision_UEBACodec.lazyInstance.value
    }
}