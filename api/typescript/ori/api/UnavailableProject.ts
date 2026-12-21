import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Failure, Failure_JsonCodec, Failure_UEBACodec} from './Failure'

export class UnavailableProject implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _error: Failure;

    constructor(project: string, error: Failure) {
        this._project = project
        this._error = error
    }

    public get project(): string {
        return this._project;
    }
    public get error(): Failure {
        return this._error;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            error: this._error
        };
    }

    public with(overrides: {project?: string; error?: Failure}): UnavailableProject {
        return new UnavailableProject(
            'project' in overrides ? overrides.project! : this._project,
            'error' in overrides ? overrides.error! : this._error
        );
    }

    public static fromPlain(obj: {project: string; error: Failure}): UnavailableProject {
        return new UnavailableProject(
            obj.project,
            obj.error
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UnavailableProject.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UnavailableProject.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UnavailableProject'
    public baboonTypeIdentifier() {
        return UnavailableProject.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return UnavailableProject.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return UnavailableProject.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return UnavailableProject.BaboonMinReaderVersions
    }
    public static jsonCodec(): UnavailableProject_JsonCodec {
        return UnavailableProject_JsonCodec.instance
    }
    public static binCodec(): UnavailableProject_UEBACodec {
        return UnavailableProject_UEBACodec.instance
    }
}

export class UnavailableProject_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: UnavailableProject): unknown {
        if (this !== UnavailableProject_JsonCodec.lazyInstance.value) {
          return UnavailableProject_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "error": Failure_JsonCodec.instance.encode(BaboonCodecContext.Default, value.error),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): UnavailableProject {
        if (this !== UnavailableProject_JsonCodec .lazyInstance.value) {
            return UnavailableProject_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new UnavailableProject (
            obj["project"] as string,
            Failure_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["error"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UnavailableProject_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UnavailableProject_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UnavailableProject'
    public baboonTypeIdentifier() {
        return UnavailableProject_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new UnavailableProject_JsonCodec())
    public static get instance(): UnavailableProject_JsonCodec {
        return UnavailableProject_JsonCodec.lazyInstance.value
    }
}

export class UnavailableProject_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: UnavailableProject, writer: BaboonBinWriter): void {
        if (this !== UnavailableProject_UEBACodec.lazyInstance.value) {
            UnavailableProject_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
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
            BinTools.writeString(writer, value.project);
            Failure_UEBACodec.instance.encode(ctx, value.error, writer);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): UnavailableProject {
        if (this !== UnavailableProject_UEBACodec .lazyInstance.value) {
            return UnavailableProject_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const error = Failure_UEBACodec.instance.decode(ctx, reader);
        return new UnavailableProject(
            project,
            error,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return UnavailableProject_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return UnavailableProject_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#UnavailableProject'
    public baboonTypeIdentifier() {
        return UnavailableProject_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new UnavailableProject_UEBACodec())
    public static get instance(): UnavailableProject_UEBACodec {
        return UnavailableProject_UEBACodec.lazyInstance.value
    }
}