import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {Failure, Failure_JsonCodec, Failure_UEBACodec} from '../../Failure'

export class Err implements BaboonGeneratedLatest {
    private readonly _error: Failure;

    constructor(error: Failure) {
        this._error = error
    }

    public get error(): Failure {
        return this._error;
    }

    public toJSON(): Record<string, unknown> {
        return {
            error: this._error
        };
    }

    public with(overrides: {error?: Failure}): Err {
        return new Err(
            'error' in overrides ? overrides.error! : this._error
        );
    }

    public static fromPlain(obj: {error: Failure}): Err {
        return new Err(
            obj.error
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Err.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Err.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactUploadStatus#err'
    public baboonTypeIdentifier() {
        return Err.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Err.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Err.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Err.BaboonMinReaderVersions
    }
    public static jsonCodec(): Err_JsonCodec {
        return Err_JsonCodec.instance
    }
    public static binCodec(): Err_UEBACodec {
        return Err_UEBACodec.instance
    }
}

export class Err_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Err): unknown {
        if (this !== Err_JsonCodec.lazyInstance.value) {
          return Err_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "error": Failure_JsonCodec.instance.encode(BaboonCodecContext.Default, value.error),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Err {
        if (this !== Err_JsonCodec .lazyInstance.value) {
            return Err_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Err (
            Failure_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["error"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Err_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Err_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactUploadStatus#err'
    public baboonTypeIdentifier() {
        return Err_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Err_JsonCodec())
    public static get instance(): Err_JsonCodec {
        return Err_JsonCodec.lazyInstance.value
    }
}

export class Err_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Err, writer: BaboonBinWriter): void {
        if (this !== Err_UEBACodec.lazyInstance.value) {
            Err_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                Failure_UEBACodec.instance.encode(ctx, value.error, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            Failure_UEBACodec.instance.encode(ctx, value.error, writer);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Err {
        if (this !== Err_UEBACodec .lazyInstance.value) {
            return Err_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 1);
        if (ctx.useIndices && indexCount !== 1) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const error = Failure_UEBACodec.instance.decode(ctx, reader);
        return new Err(
            error,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Err_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Err_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactUploadStatus#err'
    public baboonTypeIdentifier() {
        return Err_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Err_UEBACodec())
    public static get instance(): Err_UEBACodec {
        return Err_UEBACodec.lazyInstance.value
    }
}