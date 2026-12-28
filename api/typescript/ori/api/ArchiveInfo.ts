import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'

export class ArchiveInfo implements BaboonGeneratedLatest {
    private readonly _previousStatus: string;
    private readonly _disposition: string;
    private readonly _author: Author | undefined;
    private readonly _recordedAt: string | undefined;

    constructor(previousStatus: string, disposition: string, author: Author | undefined, recordedAt: string | undefined) {
        this._previousStatus = previousStatus
        this._disposition = disposition
        this._author = author
        this._recordedAt = recordedAt
    }

    public get previousStatus(): string {
        return this._previousStatus;
    }
    public get disposition(): string {
        return this._disposition;
    }
    public get author(): Author | undefined {
        return this._author;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }

    public toJSON(): Record<string, unknown> {
        return {
            previousStatus: this._previousStatus,
            disposition: this._disposition,
            author: this._author !== undefined ? this._author : undefined,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined
        };
    }

    public with(overrides: {previousStatus?: string; disposition?: string; author?: Author | undefined; recordedAt?: string | undefined}): ArchiveInfo {
        return new ArchiveInfo(
            'previousStatus' in overrides ? overrides.previousStatus! : this._previousStatus,
            'disposition' in overrides ? overrides.disposition! : this._disposition,
            'author' in overrides ? overrides.author! : this._author,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt
        );
    }

    public static fromPlain(obj: {previousStatus: string; disposition: string; author: Author | undefined; recordedAt: string | undefined}): ArchiveInfo {
        return new ArchiveInfo(
            obj.previousStatus,
            obj.disposition,
            obj.author,
            obj.recordedAt
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArchiveInfo.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArchiveInfo.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArchiveInfo'
    public baboonTypeIdentifier() {
        return ArchiveInfo.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ArchiveInfo.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ArchiveInfo.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ArchiveInfo.BaboonMinReaderVersions
    }
    public static jsonCodec(): ArchiveInfo_JsonCodec {
        return ArchiveInfo_JsonCodec.instance
    }
    public static binCodec(): ArchiveInfo_UEBACodec {
        return ArchiveInfo_UEBACodec.instance
    }
}

export class ArchiveInfo_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ArchiveInfo): unknown {
        if (this !== ArchiveInfo_JsonCodec.lazyInstance.value) {
          return ArchiveInfo_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "previousStatus": value.previousStatus,
            "disposition": value.disposition,
            "author": value.author === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ArchiveInfo {
        if (this !== ArchiveInfo_JsonCodec .lazyInstance.value) {
            return ArchiveInfo_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ArchiveInfo (
            obj["previousStatus"] as string,
            obj["disposition"] as string,
            obj["author"] === undefined || obj["author"] === null ? undefined : obj["author"] === undefined || obj["author"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArchiveInfo_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArchiveInfo_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArchiveInfo'
    public baboonTypeIdentifier() {
        return ArchiveInfo_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArchiveInfo_JsonCodec())
    public static get instance(): ArchiveInfo_JsonCodec {
        return ArchiveInfo_JsonCodec.lazyInstance.value
    }
}

export class ArchiveInfo_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ArchiveInfo, writer: BaboonBinWriter): void {
        if (this !== ArchiveInfo_UEBACodec.lazyInstance.value) {
            ArchiveInfo_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.previousStatus);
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
                BinTools.writeString(buffer, value.disposition);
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
                if (value.author === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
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
                if (value.recordedAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.recordedAt);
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
            BinTools.writeString(writer, value.previousStatus);
            BinTools.writeString(writer, value.disposition);
            if (value.author === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.author, writer);
            }
            if (value.recordedAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.recordedAt);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArchiveInfo {
        if (this !== ArchiveInfo_UEBACodec .lazyInstance.value) {
            return ArchiveInfo_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 4);
        if (ctx.useIndices && indexCount !== 4) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const previousStatus = BinTools.readString(reader);
        const disposition = BinTools.readString(reader);
        const author = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new ArchiveInfo(
            previousStatus,
            disposition,
            author,
            recordedAt,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArchiveInfo_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArchiveInfo_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArchiveInfo'
    public baboonTypeIdentifier() {
        return ArchiveInfo_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArchiveInfo_UEBACodec())
    public static get instance(): ArchiveInfo_UEBACodec {
        return ArchiveInfo_UEBACodec.lazyInstance.value
    }
}