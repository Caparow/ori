import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {ArtifactVersion, ArtifactVersion_JsonCodec, ArtifactVersion_UEBACodec} from './ArtifactVersion'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'

export class Artifact implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _taskId: string | undefined;
    private readonly _name: string;
    private readonly _revision: bigint;
    private readonly _source: string;
    private readonly _location: string;
    private readonly _size: bigint | undefined;
    private readonly _sha256: string | undefined;
    private readonly _path: string;
    private readonly _storageKey: string | undefined;
    private readonly _url: string | undefined;
    private readonly _author: Author | undefined;
    private readonly _recordedAt: string | undefined;
    private readonly _versionCount: bigint | undefined;
    private readonly _versions: Array<ArtifactVersion> | undefined;
    private readonly _more: boolean | undefined;
    private readonly _retiredRevision: bigint | undefined;

    constructor(project: string, taskId: string | undefined, name: string, revision: bigint, source: string, location: string, size: bigint | undefined, sha256: string | undefined, path: string, storageKey: string | undefined, url: string | undefined, author: Author | undefined, recordedAt: string | undefined, versionCount: bigint | undefined, versions: Array<ArtifactVersion> | undefined, more: boolean | undefined, retiredRevision: bigint | undefined) {
        this._project = project
        this._taskId = taskId
        this._name = name
        this._revision = revision
        this._source = source
        this._location = location
        this._size = size
        this._sha256 = sha256
        this._path = path
        this._storageKey = storageKey
        this._url = url
        this._author = author
        this._recordedAt = recordedAt
        this._versionCount = versionCount
        this._versions = versions
        this._more = more
        this._retiredRevision = retiredRevision
    }

    public get project(): string {
        return this._project;
    }
    public get taskId(): string | undefined {
        return this._taskId;
    }
    public get name(): string {
        return this._name;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get source(): string {
        return this._source;
    }
    public get location(): string {
        return this._location;
    }
    public get size(): bigint | undefined {
        return this._size;
    }
    public get sha256(): string | undefined {
        return this._sha256;
    }
    public get path(): string {
        return this._path;
    }
    public get storageKey(): string | undefined {
        return this._storageKey;
    }
    public get url(): string | undefined {
        return this._url;
    }
    public get author(): Author | undefined {
        return this._author;
    }
    public get recordedAt(): string | undefined {
        return this._recordedAt;
    }
    public get versionCount(): bigint | undefined {
        return this._versionCount;
    }
    public get versions(): Array<ArtifactVersion> | undefined {
        return this._versions;
    }
    public get more(): boolean | undefined {
        return this._more;
    }
    public get retiredRevision(): bigint | undefined {
        return this._retiredRevision;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            taskId: this._taskId !== undefined ? this._taskId : undefined,
            name: this._name,
            revision: this._revision,
            source: this._source,
            location: this._location,
            size: this._size !== undefined ? this._size : undefined,
            sha256: this._sha256 !== undefined ? this._sha256 : undefined,
            path: this._path,
            storageKey: this._storageKey !== undefined ? this._storageKey : undefined,
            url: this._url !== undefined ? this._url : undefined,
            author: this._author !== undefined ? this._author : undefined,
            recordedAt: this._recordedAt !== undefined ? this._recordedAt : undefined,
            versionCount: this._versionCount !== undefined ? this._versionCount : undefined,
            versions: this._versions !== undefined ? this._versions : undefined,
            more: this._more !== undefined ? this._more : undefined,
            retiredRevision: this._retiredRevision !== undefined ? this._retiredRevision : undefined
        };
    }

    public with(overrides: {project?: string; taskId?: string | undefined; name?: string; revision?: bigint; source?: string; location?: string; size?: bigint | undefined; sha256?: string | undefined; path?: string; storageKey?: string | undefined; url?: string | undefined; author?: Author | undefined; recordedAt?: string | undefined; versionCount?: bigint | undefined; versions?: Array<ArtifactVersion> | undefined; more?: boolean | undefined; retiredRevision?: bigint | undefined}): Artifact {
        return new Artifact(
            'project' in overrides ? overrides.project! : this._project,
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'name' in overrides ? overrides.name! : this._name,
            'revision' in overrides ? overrides.revision! : this._revision,
            'source' in overrides ? overrides.source! : this._source,
            'location' in overrides ? overrides.location! : this._location,
            'size' in overrides ? overrides.size! : this._size,
            'sha256' in overrides ? overrides.sha256! : this._sha256,
            'path' in overrides ? overrides.path! : this._path,
            'storageKey' in overrides ? overrides.storageKey! : this._storageKey,
            'url' in overrides ? overrides.url! : this._url,
            'author' in overrides ? overrides.author! : this._author,
            'recordedAt' in overrides ? overrides.recordedAt! : this._recordedAt,
            'versionCount' in overrides ? overrides.versionCount! : this._versionCount,
            'versions' in overrides ? overrides.versions! : this._versions,
            'more' in overrides ? overrides.more! : this._more,
            'retiredRevision' in overrides ? overrides.retiredRevision! : this._retiredRevision
        );
    }

    public static fromPlain(obj: {project: string; taskId: string | undefined; name: string; revision: bigint; source: string; location: string; size: bigint | undefined; sha256: string | undefined; path: string; storageKey: string | undefined; url: string | undefined; author: Author | undefined; recordedAt: string | undefined; versionCount: bigint | undefined; versions: Array<ArtifactVersion> | undefined; more: boolean | undefined; retiredRevision: bigint | undefined}): Artifact {
        return new Artifact(
            obj.project,
            obj.taskId,
            obj.name,
            obj.revision,
            obj.source,
            obj.location,
            obj.size,
            obj.sha256,
            obj.path,
            obj.storageKey,
            obj.url,
            obj.author,
            obj.recordedAt,
            obj.versionCount,
            obj.versions,
            obj.more,
            obj.retiredRevision
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Artifact.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Artifact.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Artifact'
    public baboonTypeIdentifier() {
        return Artifact.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Artifact.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Artifact.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Artifact.BaboonMinReaderVersions
    }
    public static jsonCodec(): Artifact_JsonCodec {
        return Artifact_JsonCodec.instance
    }
    public static binCodec(): Artifact_UEBACodec {
        return Artifact_UEBACodec.instance
    }
}

export class Artifact_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Artifact): unknown {
        if (this !== Artifact_JsonCodec.lazyInstance.value) {
          return Artifact_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "taskId": value.taskId === undefined ? null : value.taskId,
            "name": value.name,
            "revision": value.revision.toString(),
            "source": value.source,
            "location": value.location,
            "size": value.size === undefined ? null : value.size.toString(),
            "sha256": value.sha256 === undefined ? null : value.sha256,
            "path": value.path,
            "storageKey": value.storageKey === undefined ? null : value.storageKey,
            "url": value.url === undefined ? null : value.url,
            "author": value.author === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "recordedAt": value.recordedAt === undefined ? null : value.recordedAt,
            "versionCount": value.versionCount === undefined ? null : value.versionCount.toString(),
            "versions": value.versions === undefined ? null : Array.from(value.versions).map(item => ArtifactVersion_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "more": value.more === undefined ? null : value.more,
            "retiredRevision": value.retiredRevision === undefined ? null : value.retiredRevision.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Artifact {
        if (this !== Artifact_JsonCodec .lazyInstance.value) {
            return Artifact_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Artifact (
            obj["project"] as string,
            obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] === undefined || obj["taskId"] === null ? undefined : obj["taskId"] as string,
            obj["name"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["source"] as string,
            obj["location"] as string,
            obj["size"] === undefined || obj["size"] === null ? undefined : obj["size"] === undefined || obj["size"] === null ? undefined : BaboonInt64.read(obj["size"], "i64/u64"),
            obj["sha256"] === undefined || obj["sha256"] === null ? undefined : obj["sha256"] === undefined || obj["sha256"] === null ? undefined : obj["sha256"] as string,
            obj["path"] as string,
            obj["storageKey"] === undefined || obj["storageKey"] === null ? undefined : obj["storageKey"] === undefined || obj["storageKey"] === null ? undefined : obj["storageKey"] as string,
            obj["url"] === undefined || obj["url"] === null ? undefined : obj["url"] === undefined || obj["url"] === null ? undefined : obj["url"] as string,
            obj["author"] === undefined || obj["author"] === null ? undefined : obj["author"] === undefined || obj["author"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] === undefined || obj["recordedAt"] === null ? undefined : obj["recordedAt"] as string,
            obj["versionCount"] === undefined || obj["versionCount"] === null ? undefined : obj["versionCount"] === undefined || obj["versionCount"] === null ? undefined : BaboonInt64.read(obj["versionCount"], "i64/u64"),
            obj["versions"] === undefined || obj["versions"] === null ? undefined : obj["versions"] === undefined || obj["versions"] === null ? undefined : (obj["versions"] as unknown[]).map(item => ArtifactVersion_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["more"] === undefined || obj["more"] === null ? undefined : obj["more"] === undefined || obj["more"] === null ? undefined : obj["more"] as boolean,
            obj["retiredRevision"] === undefined || obj["retiredRevision"] === null ? undefined : obj["retiredRevision"] === undefined || obj["retiredRevision"] === null ? undefined : BaboonInt64.read(obj["retiredRevision"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Artifact_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Artifact_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Artifact'
    public baboonTypeIdentifier() {
        return Artifact_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Artifact_JsonCodec())
    public static get instance(): Artifact_JsonCodec {
        return Artifact_JsonCodec.lazyInstance.value
    }
}

export class Artifact_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Artifact, writer: BaboonBinWriter): void {
        if (this !== Artifact_UEBACodec.lazyInstance.value) {
            Artifact_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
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
                if (value.taskId === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.taskId);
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
                BinTools.writeString(buffer, value.name);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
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
                BinTools.writeString(buffer, value.location);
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
                if (value.storageKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.storageKey);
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
                if (value.url === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.url);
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
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.versionCount === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.versionCount);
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
                if (value.versions === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.versions).length);
                for (const item of value.versions) {
                    ArtifactVersion_UEBACodec.instance.encode(ctx, item, buffer);
                }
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
                if (value.more === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.more);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.retiredRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.retiredRevision);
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
            if (value.taskId === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.taskId);
            }
            BinTools.writeString(writer, value.name);
            BinTools.writeI64(writer, value.revision);
            BinTools.writeString(writer, value.source);
            BinTools.writeString(writer, value.location);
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
            BinTools.writeString(writer, value.path);
            if (value.storageKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.storageKey);
            }
            if (value.url === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.url);
            }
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
            if (value.versionCount === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.versionCount);
            }
            if (value.versions === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.versions).length);
                for (const item of value.versions) {
                    ArtifactVersion_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
            if (value.more === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.more);
            }
            if (value.retiredRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.retiredRevision);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Artifact {
        if (this !== Artifact_UEBACodec .lazyInstance.value) {
            return Artifact_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 16);
        if (ctx.useIndices && indexCount !== 16) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const taskId = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const name = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const source = BinTools.readString(reader);
        const location = BinTools.readString(reader);
        const size = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const sha256 = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const path = BinTools.readString(reader);
        const storageKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const url = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const author = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const recordedAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const versionCount = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const versions = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => ArtifactVersion_UEBACodec.instance.decode(ctx, reader)));
        const more = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const retiredRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        return new Artifact(
            project,
            taskId,
            name,
            revision,
            source,
            location,
            size,
            sha256,
            path,
            storageKey,
            url,
            author,
            recordedAt,
            versionCount,
            versions,
            more,
            retiredRevision,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Artifact_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Artifact_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Artifact'
    public baboonTypeIdentifier() {
        return Artifact_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Artifact_UEBACodec())
    public static get instance(): Artifact_UEBACodec {
        return Artifact_UEBACodec.lazyInstance.value
    }
}