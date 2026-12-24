import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {FailureDetail, FailureDetail_JsonCodec, FailureDetail_UEBACodec} from './FailureDetail'

export class Failure implements BaboonGeneratedLatest {
    private readonly _code: string;
    private readonly _message: string;
    private readonly _fix: string;
    private readonly _detail: FailureDetail | undefined;
    private readonly _cause: string | undefined;

    constructor(code: string, message: string, fix: string, detail: FailureDetail | undefined, cause: string | undefined) {
        this._code = code
        this._message = message
        this._fix = fix
        this._detail = detail
        this._cause = cause
    }

    public get code(): string {
        return this._code;
    }
    public get message(): string {
        return this._message;
    }
    public get fix(): string {
        return this._fix;
    }
    public get detail(): FailureDetail | undefined {
        return this._detail;
    }
    public get cause(): string | undefined {
        return this._cause;
    }

    public toJSON(): Record<string, unknown> {
        return {
            code: this._code,
            message: this._message,
            fix: this._fix,
            detail: this._detail !== undefined ? this._detail : undefined,
            cause: this._cause !== undefined ? this._cause : undefined
        };
    }

    public with(overrides: {code?: string; message?: string; fix?: string; detail?: FailureDetail | undefined; cause?: string | undefined}): Failure {
        return new Failure(
            'code' in overrides ? overrides.code! : this._code,
            'message' in overrides ? overrides.message! : this._message,
            'fix' in overrides ? overrides.fix! : this._fix,
            'detail' in overrides ? overrides.detail! : this._detail,
            'cause' in overrides ? overrides.cause! : this._cause
        );
    }

    public static fromPlain(obj: {code: string; message: string; fix: string; detail: FailureDetail | undefined; cause: string | undefined}): Failure {
        return new Failure(
            obj.code,
            obj.message,
            obj.fix,
            obj.detail,
            obj.cause
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Failure.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Failure.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Failure'
    public baboonTypeIdentifier() {
        return Failure.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Failure.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Failure.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Failure.BaboonMinReaderVersions
    }
    public static jsonCodec(): Failure_JsonCodec {
        return Failure_JsonCodec.instance
    }
    public static binCodec(): Failure_UEBACodec {
        return Failure_UEBACodec.instance
    }
}

export class Failure_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Failure): unknown {
        if (this !== Failure_JsonCodec.lazyInstance.value) {
          return Failure_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "code": value.code,
            "message": value.message,
            "fix": value.fix,
            "detail": value.detail === undefined ? null : FailureDetail_JsonCodec.instance.encode(BaboonCodecContext.Default, value.detail),
            "cause": value.cause === undefined ? null : value.cause,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Failure {
        if (this !== Failure_JsonCodec .lazyInstance.value) {
            return Failure_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Failure (
            obj["code"] as string,
            obj["message"] as string,
            obj["fix"] as string,
            obj["detail"] === undefined || obj["detail"] === null ? undefined : obj["detail"] === undefined || obj["detail"] === null ? undefined : FailureDetail_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["detail"]),
            obj["cause"] === undefined || obj["cause"] === null ? undefined : obj["cause"] === undefined || obj["cause"] === null ? undefined : obj["cause"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Failure_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Failure_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Failure'
    public baboonTypeIdentifier() {
        return Failure_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Failure_JsonCodec())
    public static get instance(): Failure_JsonCodec {
        return Failure_JsonCodec.lazyInstance.value
    }
}

export class Failure_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Failure, writer: BaboonBinWriter): void {
        if (this !== Failure_UEBACodec.lazyInstance.value) {
            Failure_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.code);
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
                BinTools.writeString(buffer, value.message);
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
                BinTools.writeString(buffer, value.fix);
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
                if (value.detail === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                FailureDetail_UEBACodec.instance.encode(ctx, value.detail, buffer);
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
                if (value.cause === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.cause);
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
            BinTools.writeString(writer, value.code);
            BinTools.writeString(writer, value.message);
            BinTools.writeString(writer, value.fix);
            if (value.detail === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                FailureDetail_UEBACodec.instance.encode(ctx, value.detail, writer);
            }
            if (value.cause === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.cause);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Failure {
        if (this !== Failure_UEBACodec .lazyInstance.value) {
            return Failure_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 5);
        if (ctx.useIndices && indexCount !== 5) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const code = BinTools.readString(reader);
        const message = BinTools.readString(reader);
        const fix = BinTools.readString(reader);
        const detail = (BinTools.readByte(reader) === 0 ? undefined : FailureDetail_UEBACodec.instance.decode(ctx, reader));
        const cause = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new Failure(
            code,
            message,
            fix,
            detail,
            cause,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Failure_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Failure_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Failure'
    public baboonTypeIdentifier() {
        return Failure_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Failure_UEBACodec())
    public static get instance(): Failure_UEBACodec {
        return Failure_UEBACodec.lazyInstance.value
    }
}