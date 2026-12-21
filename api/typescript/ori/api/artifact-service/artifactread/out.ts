import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class Out implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _path: string;
    private readonly _bytesBase64: string;
    private readonly _offset: bigint;
    private readonly _eof: boolean;
    private readonly _nextOffset: bigint;
    private readonly _size: bigint;
    private readonly _sha256: string;

    constructor(project: string, path: string, bytesBase64: string, offset: bigint, eof: boolean, nextOffset: bigint, size: bigint, sha256: string) {
        this._project = project
        this._path = path
        this._bytesBase64 = bytesBase64
        this._offset = offset
        this._eof = eof
        this._nextOffset = nextOffset
        this._size = size
        this._sha256 = sha256
    }

    public get project(): string {
        return this._project;
    }
    public get path(): string {
        return this._path;
    }
    public get bytesBase64(): string {
        return this._bytesBase64;
    }
    public get offset(): bigint {
        return this._offset;
    }
    public get eof(): boolean {
        return this._eof;
    }
    public get nextOffset(): bigint {
        return this._nextOffset;
    }
    public get size(): bigint {
        return this._size;
    }
    public get sha256(): string {
        return this._sha256;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            path: this._path,
            bytesBase64: this._bytesBase64,
            offset: this._offset,
            eof: this._eof,
            nextOffset: this._nextOffset,
            size: this._size,
            sha256: this._sha256
        };
    }

    public with(overrides: {project?: string; path?: string; bytesBase64?: string; offset?: bigint; eof?: boolean; nextOffset?: bigint; size?: bigint; sha256?: string}): Out {
        return new Out(
            'project' in overrides ? overrides.project! : this._project,
            'path' in overrides ? overrides.path! : this._path,
            'bytesBase64' in overrides ? overrides.bytesBase64! : this._bytesBase64,
            'offset' in overrides ? overrides.offset! : this._offset,
            'eof' in overrides ? overrides.eof! : this._eof,
            'nextOffset' in overrides ? overrides.nextOffset! : this._nextOffset,
            'size' in overrides ? overrides.size! : this._size,
            'sha256' in overrides ? overrides.sha256! : this._sha256
        );
    }

    public static fromPlain(obj: {project: string; path: string; bytesBase64: string; offset: bigint; eof: boolean; nextOffset: bigint; size: bigint; sha256: string}): Out {
        return new Out(
            obj.project,
            obj.path,
            obj.bytesBase64,
            obj.offset,
            obj.eof,
            obj.nextOffset,
            obj.size,
            obj.sha256
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactRead#out'
    public baboonTypeIdentifier() {
        return Out.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Out.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Out.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Out.BaboonMinReaderVersions
    }
    public static jsonCodec(): Out_JsonCodec {
        return Out_JsonCodec.instance
    }
    public static binCodec(): Out_UEBACodec {
        return Out_UEBACodec.instance
    }
}

export class Out_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Out): unknown {
        if (this !== Out_JsonCodec.lazyInstance.value) {
          return Out_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "path": value.path,
            "bytesBase64": value.bytesBase64,
            "offset": value.offset.toString(),
            "eof": value.eof,
            "nextOffset": value.nextOffset.toString(),
            "size": value.size.toString(),
            "sha256": value.sha256,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Out {
        if (this !== Out_JsonCodec .lazyInstance.value) {
            return Out_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Out (
            obj["project"] as string,
            obj["path"] as string,
            obj["bytesBase64"] as string,
            BaboonInt64.read(obj["offset"], "i64/u64"),
            obj["eof"] as boolean,
            BaboonInt64.read(obj["nextOffset"], "i64/u64"),
            BaboonInt64.read(obj["size"], "i64/u64"),
            obj["sha256"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactRead#out'
    public baboonTypeIdentifier() {
        return Out_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_JsonCodec())
    public static get instance(): Out_JsonCodec {
        return Out_JsonCodec.lazyInstance.value
    }
}

export class Out_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Out, writer: BaboonBinWriter): void {
        if (this !== Out_UEBACodec.lazyInstance.value) {
            Out_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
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
                BinTools.writeString(buffer, value.path);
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
                BinTools.writeString(buffer, value.bytesBase64);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.offset);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.eof);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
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
                
                BinTools.writeI64(buffer, value.size);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.sha256);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.path);
            BinTools.writeString(writer, value.bytesBase64);
            BinTools.writeI64(writer, value.offset);
            BinTools.writeBool(writer, value.eof);
            BinTools.writeI64(writer, value.nextOffset);
            BinTools.writeI64(writer, value.size);
            BinTools.writeString(writer, value.sha256);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out {
        if (this !== Out_UEBACodec .lazyInstance.value) {
            return Out_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 4);
        if (ctx.useIndices && indexCount !== 4) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const path = BinTools.readString(reader);
        const bytesBase64 = BinTools.readString(reader);
        const offset = BinTools.readI64(reader);
        const eof = BinTools.readBool(reader);
        const nextOffset = BinTools.readI64(reader);
        const size = BinTools.readI64(reader);
        const sha256 = BinTools.readString(reader);
        return new Out(
            project,
            path,
            bytesBase64,
            offset,
            eof,
            nextOffset,
            size,
            sha256,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Out_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Out_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactRead#out'
    public baboonTypeIdentifier() {
        return Out_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_UEBACodec())
    public static get instance(): Out_UEBACodec {
        return Out_UEBACodec.lazyInstance.value
    }
}