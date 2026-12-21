import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class UploadStatusInfo implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _upload: string;
    private readonly _nextOffset: bigint;
    private readonly _maxChunkBytes: bigint;
    private readonly _revision: bigint | undefined;

    constructor(project: string, upload: string, nextOffset: bigint, maxChunkBytes: bigint, revision: bigint | undefined) {
        this._project = project
        this._upload = upload
        this._nextOffset = nextOffset
        this._maxChunkBytes = maxChunkBytes
        this._revision = revision
    }

    public get project(): string {
        return this._project;
    }
    public get upload(): string {
        return this._upload;
    }
    public get nextOffset(): bigint {
        return this._nextOffset;
    }
    public get maxChunkBytes(): bigint {
        return this._maxChunkBytes;
    }
    public get revision(): bigint | undefined {
        return this._revision;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            upload: this._upload,
            nextOffset: this._nextOffset,
            maxChunkBytes: this._maxChunkBytes,
            revision: this._revision !== undefined ? this._revision : undefined
        };
    }

    public with(overrides: {project?: string; upload?: string; nextOffset?: bigint; maxChunkBytes?: bigint; revision?: bigint | undefined}): UploadStatusInfo {
        return new UploadStatusInfo(
            'project' in overrides ? overrides.project! : this._project,
            'upload' in overrides ? overrides.upload! : this._upload,
            'nextOffset' in overrides ? overrides.nextOffset! : this._nextOffset,
            'maxChunkBytes' in overrides ? overrides.maxChunkBytes! : this._maxChunkBytes,
            'revision' in overrides ? overrides.revision! : this._revision
        );
    }

    public static fromPlain(obj: {project: string; upload: string; nextOffset: bigint; maxChunkBytes: bigint; revision: bigint | undefined}): UploadStatusInfo {
        return new UploadStatusInfo(
            obj.project,
            obj.upload,
            obj.nextOffset,
            obj.maxChunkBytes,
            obj.revision
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UploadStatusInfo.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UploadStatusInfo.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UploadStatusInfo'
    public baboonTypeIdentifier() {
        return UploadStatusInfo.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return UploadStatusInfo.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return UploadStatusInfo.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return UploadStatusInfo.BaboonMinReaderVersions
    }
    public static jsonCodec(): UploadStatusInfo_JsonCodec {
        return UploadStatusInfo_JsonCodec.instance
    }
    public static binCodec(): UploadStatusInfo_UEBACodec {
        return UploadStatusInfo_UEBACodec.instance
    }
}

export class UploadStatusInfo_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: UploadStatusInfo): unknown {
        if (this !== UploadStatusInfo_JsonCodec.lazyInstance.value) {
          return UploadStatusInfo_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "upload": value.upload,
            "nextOffset": value.nextOffset.toString(),
            "maxChunkBytes": value.maxChunkBytes.toString(),
            "revision": value.revision === undefined ? null : value.revision.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): UploadStatusInfo {
        if (this !== UploadStatusInfo_JsonCodec .lazyInstance.value) {
            return UploadStatusInfo_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new UploadStatusInfo (
            obj["project"] as string,
            obj["upload"] as string,
            BaboonInt64.read(obj["nextOffset"], "i64/u64"),
            BaboonInt64.read(obj["maxChunkBytes"], "i64/u64"),
            obj["revision"] === undefined || obj["revision"] === null ? undefined : obj["revision"] === undefined || obj["revision"] === null ? undefined : BaboonInt64.read(obj["revision"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UploadStatusInfo_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UploadStatusInfo_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UploadStatusInfo'
    public baboonTypeIdentifier() {
        return UploadStatusInfo_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new UploadStatusInfo_JsonCodec())
    public static get instance(): UploadStatusInfo_JsonCodec {
        return UploadStatusInfo_JsonCodec.lazyInstance.value
    }
}

export class UploadStatusInfo_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: UploadStatusInfo, writer: BaboonBinWriter): void {
        if (this !== UploadStatusInfo_UEBACodec.lazyInstance.value) {
            UploadStatusInfo_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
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
                BinTools.writeString(buffer, value.upload);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.nextOffset);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.maxChunkBytes);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.revision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.revision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.upload);
            BinTools.writeI64(writer, value.nextOffset);
            BinTools.writeI64(writer, value.maxChunkBytes);
            if (value.revision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.revision);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): UploadStatusInfo {
        if (this !== UploadStatusInfo_UEBACodec .lazyInstance.value) {
            return UploadStatusInfo_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 3);
        if (ctx.useIndices && indexCount !== 3) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const upload = BinTools.readString(reader);
        const nextOffset = BinTools.readI64(reader);
        const maxChunkBytes = BinTools.readI64(reader);
        const revision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        return new UploadStatusInfo(
            project,
            upload,
            nextOffset,
            maxChunkBytes,
            revision,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UploadStatusInfo_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UploadStatusInfo_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UploadStatusInfo'
    public baboonTypeIdentifier() {
        return UploadStatusInfo_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new UploadStatusInfo_UEBACodec())
    public static get instance(): UploadStatusInfo_UEBACodec {
        return UploadStatusInfo_UEBACodec.lazyInstance.value
    }
}