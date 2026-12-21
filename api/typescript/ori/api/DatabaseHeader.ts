import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class DatabaseHeader implements BaboonGeneratedLatest {
    private readonly _applicationId: bigint;
    private readonly _version: bigint;

    constructor(applicationId: bigint, version: bigint) {
        this._applicationId = applicationId
        this._version = version
    }

    public get applicationId(): bigint {
        return this._applicationId;
    }
    public get version(): bigint {
        return this._version;
    }

    public toJSON(): Record<string, unknown> {
        return {
            applicationId: this._applicationId,
            version: this._version
        };
    }

    public with(overrides: {applicationId?: bigint; version?: bigint}): DatabaseHeader {
        return new DatabaseHeader(
            'applicationId' in overrides ? overrides.applicationId! : this._applicationId,
            'version' in overrides ? overrides.version! : this._version
        );
    }

    public static fromPlain(obj: {applicationId: bigint; version: bigint}): DatabaseHeader {
        return new DatabaseHeader(
            obj.applicationId,
            obj.version
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DatabaseHeader.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DatabaseHeader.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DatabaseHeader'
    public baboonTypeIdentifier() {
        return DatabaseHeader.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return DatabaseHeader.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return DatabaseHeader.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return DatabaseHeader.BaboonMinReaderVersions
    }
    public static jsonCodec(): DatabaseHeader_JsonCodec {
        return DatabaseHeader_JsonCodec.instance
    }
    public static binCodec(): DatabaseHeader_UEBACodec {
        return DatabaseHeader_UEBACodec.instance
    }
}

export class DatabaseHeader_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: DatabaseHeader): unknown {
        if (this !== DatabaseHeader_JsonCodec.lazyInstance.value) {
          return DatabaseHeader_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "applicationId": value.applicationId.toString(),
            "version": value.version.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): DatabaseHeader {
        if (this !== DatabaseHeader_JsonCodec .lazyInstance.value) {
            return DatabaseHeader_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new DatabaseHeader (
            BaboonInt64.read(obj["applicationId"], "i64/u64"),
            BaboonInt64.read(obj["version"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DatabaseHeader_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DatabaseHeader_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DatabaseHeader'
    public baboonTypeIdentifier() {
        return DatabaseHeader_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new DatabaseHeader_JsonCodec())
    public static get instance(): DatabaseHeader_JsonCodec {
        return DatabaseHeader_JsonCodec.lazyInstance.value
    }
}

export class DatabaseHeader_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: DatabaseHeader, writer: BaboonBinWriter): void {
        if (this !== DatabaseHeader_UEBACodec.lazyInstance.value) {
            DatabaseHeader_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.applicationId);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.version);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.applicationId);
            BinTools.writeI64(writer, value.version);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): DatabaseHeader {
        if (this !== DatabaseHeader_UEBACodec .lazyInstance.value) {
            return DatabaseHeader_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 0);
        if (ctx.useIndices && indexCount !== 0) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const applicationId = BinTools.readI64(reader);
        const version = BinTools.readI64(reader);
        return new DatabaseHeader(
            applicationId,
            version,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DatabaseHeader_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DatabaseHeader_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DatabaseHeader'
    public baboonTypeIdentifier() {
        return DatabaseHeader_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new DatabaseHeader_UEBACodec())
    public static get instance(): DatabaseHeader_UEBACodec {
        return DatabaseHeader_UEBACodec.lazyInstance.value
    }
}