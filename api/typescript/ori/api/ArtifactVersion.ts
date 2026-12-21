import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'

export class ArtifactVersion implements BaboonGeneratedLatest {
    private readonly _revision: bigint;
    private readonly _size: bigint | undefined;
    private readonly _sha256: string | undefined;
    private readonly _source: string;
    private readonly _author: Author | undefined;
    private readonly _recordedAt: string | undefined;

    constructor(revision: bigint, size: bigint | undefined, sha256: string | undefined, source: string, author: Author | undefined, recordedAt: string | undefined) {
        this._revision = revision
        this._size = size
        this._sha256 = sha256
        this._source = source
        this._author = author
        this._recordedAt = recordedAt
    }

    public get revision(): bigint {
        return this._revision;
    }
    public get size(): bigint | undefined {
        return this._size;
    }
    public get sha256(): string | undefined {
        return this._sha256;
    }
    public get source(): string {
        return this._source;
    }
    public get author(): Author | undefined {
        return this._author;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }

    public toJSON(): Record<string, unknown> {
        return {
            revision: this._revision,
            size: this._size !== undefined ? this._size : undefined,
            sha256: this._sha256 !== undefined ? this._sha256 : undefined,
            source: this._source,
            author: this._author !== undefined ? this._author : undefined,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined
        };
    }

    public with(overrides: {revision?: bigint; size?: bigint | undefined; sha256?: string | undefined; source?: string; author?: Author | undefined; recordedAt?: string | undefined}): ArtifactVersion {
        return new ArtifactVersion(
            'revision' in overrides ? overrides.revision! : this._revision,
            'size' in overrides ? overrides.size! : this._size,
            'sha256' in overrides ? overrides.sha256! : this._sha256,
            'source' in overrides ? overrides.source! : this._source,
            'author' in overrides ? overrides.author! : this._author,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt
        );
    }

    public static fromPlain(obj: {revision: bigint; size: bigint | undefined; sha256: string | undefined; source: string; author: Author | undefined; recordedAt: string | undefined}): ArtifactVersion {
        return new ArtifactVersion(
            obj.revision,
            obj.size,
            obj.sha256,
            obj.source,
            obj.author,
            obj.recordedAt
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactVersion.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactVersion.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactVersion'
    public baboonTypeIdentifier() {
        return ArtifactVersion.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ArtifactVersion.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ArtifactVersion.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ArtifactVersion.BaboonMinReaderVersions
    }
    public static jsonCodec(): ArtifactVersion_JsonCodec {
        return ArtifactVersion_JsonCodec.instance
    }
    public static binCodec(): ArtifactVersion_UEBACodec {
        return ArtifactVersion_UEBACodec.instance
    }
}

export class ArtifactVersion_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ArtifactVersion): unknown {
        if (this !== ArtifactVersion_JsonCodec.lazyInstance.value) {
          return ArtifactVersion_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "revision": value.revision.toString(),
            "size": value.size === undefined ? null : value.size.toString(),
            "sha256": value.sha256 === undefined ? null : value.sha256,
            "source": value.source,
            "author": value.author === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ArtifactVersion {
        if (this !== ArtifactVersion_JsonCodec .lazyInstance.value) {
            return ArtifactVersion_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ArtifactVersion (
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["size"] === undefined || obj["size"] === null ? undefined : obj["size"] === undefined || obj["size"] === null ? undefined : BaboonInt64.read(obj["size"], "i64/u64"),
            obj["sha256"] === undefined || obj["sha256"] === null ? undefined : obj["sha256"] === undefined || obj["sha256"] === null ? undefined : obj["sha256"] as string,
            obj["source"] as string,
            obj["author"] === undefined || obj["author"] === null ? undefined : obj["author"] === undefined || obj["author"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactVersion_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactVersion_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactVersion'
    public baboonTypeIdentifier() {
        return ArtifactVersion_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArtifactVersion_JsonCodec())
    public static get instance(): ArtifactVersion_JsonCodec {
        return ArtifactVersion_JsonCodec.lazyInstance.value
    }
}

export class ArtifactVersion_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ArtifactVersion, writer: BaboonBinWriter): void {
        if (this !== ArtifactVersion_UEBACodec.lazyInstance.value) {
            ArtifactVersion_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.size === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.size);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.sha256 === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.sha256);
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
                BinTools.writeString(buffer, value.source);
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
            BinTools.writeI64(writer, value.revision);
            if (value.size === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.size);
            }
            if (value.sha256 === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.sha256);
            }
            BinTools.writeString(writer, value.source);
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
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ArtifactVersion {
        if (this !== ArtifactVersion_UEBACodec .lazyInstance.value) {
            return ArtifactVersion_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 5);
        if (ctx.useIndices && indexCount !== 5) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const revision = BinTools.readI64(reader);
        const size = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const sha256 = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const source = BinTools.readString(reader);
        const author = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new ArtifactVersion(
            revision,
            size,
            sha256,
            source,
            author,
            recordedAt,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ArtifactVersion_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ArtifactVersion_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ArtifactVersion'
    public baboonTypeIdentifier() {
        return ArtifactVersion_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ArtifactVersion_UEBACodec())
    public static get instance(): ArtifactVersion_UEBACodec {
        return ArtifactVersion_UEBACodec.lazyInstance.value
    }
}