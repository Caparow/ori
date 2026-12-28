import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'

export class Out implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _dryRun: boolean;
    private readonly _tasks: bigint;
    private readonly _artifacts: bigint;
    private readonly _versions: bigint;
    private readonly _snapshot: string | undefined;
    private readonly _cleanupPending: boolean;

    constructor(project: string, dryRun: boolean, tasks: bigint, artifacts: bigint, versions: bigint, snapshot: string | undefined, cleanupPending: boolean) {
        this._project = project
        this._dryRun = dryRun
        this._tasks = tasks
        this._artifacts = artifacts
        this._versions = versions
        this._snapshot = snapshot
        this._cleanupPending = cleanupPending
    }

    public get project(): string {
        return this._project;
    }
    public get dryRun(): boolean {
        return this._dryRun;
    }
    public get tasks(): bigint {
        return this._tasks;
    }
    public get artifacts(): bigint {
        return this._artifacts;
    }
    public get versions(): bigint {
        return this._versions;
    }
    public get snapshot(): string | undefined {
        return this._snapshot;
    }
    public get cleanupPending(): boolean {
        return this._cleanupPending;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            dryRun: this._dryRun,
            tasks: this._tasks,
            artifacts: this._artifacts,
            versions: this._versions,
            snapshot: this._snapshot !== undefined ? this._snapshot : undefined,
            cleanupPending: this._cleanupPending
        };
    }

    public with(overrides: {project?: string; dryRun?: boolean; tasks?: bigint; artifacts?: bigint; versions?: bigint; snapshot?: string | undefined; cleanupPending?: boolean}): Out {
        return new Out(
            'project' in overrides ? overrides.project! : this._project,
            'dryRun' in overrides ? overrides.dryRun! : this._dryRun,
            'tasks' in overrides ? overrides.tasks! : this._tasks,
            'artifacts' in overrides ? overrides.artifacts! : this._artifacts,
            'versions' in overrides ? overrides.versions! : this._versions,
            'snapshot' in overrides ? overrides.snapshot! : this._snapshot,
            'cleanupPending' in overrides ? overrides.cleanupPending! : this._cleanupPending
        );
    }

    public static fromPlain(obj: {project: string; dryRun: boolean; tasks: bigint; artifacts: bigint; versions: bigint; snapshot: string | undefined; cleanupPending: boolean}): Out {
        return new Out(
            obj.project,
            obj.dryRun,
            obj.tasks,
            obj.artifacts,
            obj.versions,
            obj.snapshot,
            obj.cleanupPending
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactDelete#out'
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
            "dryRun": value.dryRun,
            "tasks": value.tasks.toString(),
            "artifacts": value.artifacts.toString(),
            "versions": value.versions.toString(),
            "snapshot": value.snapshot === undefined ? null : value.snapshot,
            "cleanupPending": value.cleanupPending,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Out {
        if (this !== Out_JsonCodec .lazyInstance.value) {
            return Out_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Out (
            obj["project"] as string,
            obj["dryRun"] as boolean,
            BaboonInt64.read(obj["tasks"], "i64/u64"),
            BaboonInt64.read(obj["artifacts"], "i64/u64"),
            BaboonInt64.read(obj["versions"], "i64/u64"),
            obj["snapshot"] === undefined || obj["snapshot"] === null ? undefined : obj["snapshot"] === undefined || obj["snapshot"] === null ? undefined : obj["snapshot"] as string,
            obj["cleanupPending"] as boolean,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactDelete#out'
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
                
                BinTools.writeBool(buffer, value.dryRun);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.tasks);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.artifacts);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.versions);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.snapshot === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.snapshot);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.cleanupPending);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.project);
            BinTools.writeBool(writer, value.dryRun);
            BinTools.writeI64(writer, value.tasks);
            BinTools.writeI64(writer, value.artifacts);
            BinTools.writeI64(writer, value.versions);
            if (value.snapshot === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.snapshot);
            }
            BinTools.writeBool(writer, value.cleanupPending);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Out {
        if (this !== Out_UEBACodec .lazyInstance.value) {
            return Out_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 2);
        if (ctx.useIndices && indexCount !== 2) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const dryRun = BinTools.readBool(reader);
        const tasks = BinTools.readI64(reader);
        const artifacts = BinTools.readI64(reader);
        const versions = BinTools.readI64(reader);
        const snapshot = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const cleanupPending = BinTools.readBool(reader);
        return new Out(
            project,
            dryRun,
            tasks,
            artifacts,
            versions,
            snapshot,
            cleanupPending,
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
    public static readonly BaboonTypeIdentifier = 'ori.api/ArtifactService/artifactDelete#out'
    public baboonTypeIdentifier() {
        return Out_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Out_UEBACodec())
    public static get instance(): Out_UEBACodec {
        return Out_UEBACodec.lazyInstance.value
    }
}