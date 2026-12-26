import {type BaboonGeneratedLatest} from '../../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from '../../Author'

export class In implements BaboonGeneratedLatest {
    private readonly _lens: string | undefined;
    private readonly _verdict: string | undefined;
    private readonly _revisionReviewed: string | undefined;
    private readonly _artifact: string | undefined;
    private readonly _artifactOwner: string | undefined;
    private readonly _artifactRevision: bigint | undefined;
    private readonly _author: Author;
    private readonly _evidence: string | undefined;
    private readonly _ifRevision: bigint | undefined;
    private readonly _project: string;
    private readonly _requestKey: string | undefined;
    private readonly _task: string;
    private readonly _text: string;
    private readonly _workingRevision: string | undefined;

    constructor(lens: string | undefined, verdict: string | undefined, revisionReviewed: string | undefined, artifact: string | undefined, artifactOwner: string | undefined, artifactRevision: bigint | undefined, author: Author, evidence: string | undefined, ifRevision: bigint | undefined, project: string, requestKey: string | undefined, task: string, text: string, workingRevision: string | undefined) {
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._artifact = artifact
        this._artifactOwner = artifactOwner
        this._artifactRevision = artifactRevision
        this._author = author
        this._evidence = evidence
        this._ifRevision = ifRevision
        this._project = project
        this._requestKey = requestKey
        this._task = task
        this._text = text
        this._workingRevision = workingRevision
    }

    public get lens(): string | undefined {
        return this._lens;
    }
    public get verdict(): string | undefined {
        return this._verdict;
    }
    public get revisionReviewed(): string | undefined {
        return this._revisionReviewed;
    }
    public get artifact(): string | undefined {
        return this._artifact;
    }
    public get artifactOwner(): string | undefined {
        return this._artifactOwner;
    }
    public get artifactRevision(): bigint | undefined {
        return this._artifactRevision;
    }
    public get author(): Author {
        return this._author;
    }
    public get evidence(): string | undefined {
        return this._evidence;
    }
    public get ifRevision(): bigint | undefined {
        return this._ifRevision;
    }
    public get project(): string {
        return this._project;
    }
    public get requestKey(): string | undefined {
        return this._requestKey;
    }
    public get task(): string {
        return this._task;
    }
    public get text(): string {
        return this._text;
    }
    public get workingRevision(): string | undefined {
        return this._workingRevision;
    }

    public toJSON(): Record<string, unknown> {
        return {
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            artifact: this._artifact !== undefined ? this._artifact : undefined,
            artifactOwner: this._artifactOwner !== undefined ? this._artifactOwner : undefined,
            artifactRevision: this._artifactRevision !== undefined ? this._artifactRevision : undefined,
            author: this._author,
            evidence: this._evidence !== undefined ? this._evidence : undefined,
            ifRevision: this._ifRevision !== undefined ? this._ifRevision : undefined,
            project: this._project,
            requestKey: this._requestKey !== undefined ? this._requestKey : undefined,
            task: this._task,
            text: this._text,
            workingRevision: this._workingRevision !== undefined ? this._workingRevision : undefined
        };
    }

    public with(overrides: {lens?: string | undefined; verdict?: string | undefined; revisionReviewed?: string | undefined; artifact?: string | undefined; artifactOwner?: string | undefined; artifactRevision?: bigint | undefined; author?: Author; evidence?: string | undefined; ifRevision?: bigint | undefined; project?: string; requestKey?: string | undefined; task?: string; text?: string; workingRevision?: string | undefined}): In {
        return new In(
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'artifact' in overrides ? overrides.artifact! : this._artifact,
            'artifactOwner' in overrides ? overrides.artifactOwner! : this._artifactOwner,
            'artifactRevision' in overrides ? overrides.artifactRevision! : this._artifactRevision,
            'author' in overrides ? overrides.author! : this._author,
            'evidence' in overrides ? overrides.evidence! : this._evidence,
            'ifRevision' in overrides ? overrides.ifRevision! : this._ifRevision,
            'project' in overrides ? overrides.project! : this._project,
            'requestKey' in overrides ? overrides.requestKey! : this._requestKey,
            'task' in overrides ? overrides.task! : this._task,
            'text' in overrides ? overrides.text! : this._text,
            'workingRevision' in overrides ? overrides.workingRevision! : this._workingRevision
        );
    }

    public static fromPlain(obj: {lens: string | undefined; verdict: string | undefined; revisionReviewed: string | undefined; artifact: string | undefined; artifactOwner: string | undefined; artifactRevision: bigint | undefined; author: Author; evidence: string | undefined; ifRevision: bigint | undefined; project: string; requestKey: string | undefined; task: string; text: string; workingRevision: string | undefined}): In {
        return new In(
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.artifact,
            obj.artifactOwner,
            obj.artifactRevision,
            obj.author,
            obj.evidence,
            obj.ifRevision,
            obj.project,
            obj.requestKey,
            obj.task,
            obj.text,
            obj.workingRevision
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskLog#in'
    public baboonTypeIdentifier() {
        return In.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return In.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return In.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return In.BaboonMinReaderVersions
    }
    public static jsonCodec(): In_JsonCodec {
        return In_JsonCodec.instance
    }
    public static binCodec(): In_UEBACodec {
        return In_UEBACodec.instance
    }
}

export class In_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: In): unknown {
        if (this !== In_JsonCodec.lazyInstance.value) {
          return In_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "lens": value.lens === undefined ? null : value.lens,
            "verdict": value.verdict === undefined ? null : value.verdict,
            "revisionReviewed": value.revisionReviewed === undefined ? null : value.revisionReviewed,
            "artifact": value.artifact === undefined ? null : value.artifact,
            "artifactOwner": value.artifactOwner === undefined ? null : value.artifactOwner,
            "artifactRevision": value.artifactRevision === undefined ? null : value.artifactRevision.toString(),
            "author": Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "evidence": value.evidence === undefined ? null : value.evidence,
            "ifRevision": value.ifRevision === undefined ? null : value.ifRevision.toString(),
            "project": value.project,
            "requestKey": value.requestKey === undefined ? null : value.requestKey,
            "task": value.task,
            "text": value.text,
            "workingRevision": value.workingRevision === undefined ? null : value.workingRevision,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): In {
        if (this !== In_JsonCodec .lazyInstance.value) {
            return In_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new In (
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] as string,
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] as string,
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] as string,
            obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] as string,
            obj["artifactOwner"] === undefined || obj["artifactOwner"] === null ? undefined : obj["artifactOwner"] === undefined || obj["artifactOwner"] === null ? undefined : obj["artifactOwner"] as string,
            obj["artifactRevision"] === undefined || obj["artifactRevision"] === null ? undefined : obj["artifactRevision"] === undefined || obj["artifactRevision"] === null ? undefined : BaboonInt64.read(obj["artifactRevision"], "i64/u64"),
            Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] as string,
            obj["ifRevision"] === undefined || obj["ifRevision"] === null ? undefined : obj["ifRevision"] === undefined || obj["ifRevision"] === null ? undefined : BaboonInt64.read(obj["ifRevision"], "i64/u64"),
            obj["project"] as string,
            obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] as string,
            obj["task"] as string,
            obj["text"] as string,
            obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskLog#in'
    public baboonTypeIdentifier() {
        return In_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_JsonCodec())
    public static get instance(): In_JsonCodec {
        return In_JsonCodec.lazyInstance.value
    }
}

export class In_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: In, writer: BaboonBinWriter): void {
        if (this !== In_UEBACodec.lazyInstance.value) {
            In_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.lens === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.lens);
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
                if (value.verdict === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.verdict);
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
                if (value.revisionReviewed === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.revisionReviewed);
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
                if (value.artifact === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.artifact);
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
                if (value.artifactOwner === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.artifactOwner);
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
                if (value.artifactRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.artifactRevision);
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
                Author_UEBACodec.instance.encode(ctx, value.author, buffer);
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
                if (value.evidence === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.evidence);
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
                if (value.ifRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.ifRevision);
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
                if (value.requestKey === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.requestKey);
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
                BinTools.writeString(buffer, value.task);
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
                BinTools.writeString(buffer, value.text);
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
                if (value.workingRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.workingRevision);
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
            if (value.lens === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.lens);
            }
            if (value.verdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.verdict);
            }
            if (value.revisionReviewed === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.revisionReviewed);
            }
            if (value.artifact === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.artifact);
            }
            if (value.artifactOwner === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.artifactOwner);
            }
            if (value.artifactRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.artifactRevision);
            }
            Author_UEBACodec.instance.encode(ctx, value.author, writer);
            if (value.evidence === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.evidence);
            }
            if (value.ifRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ifRevision);
            }
            BinTools.writeString(writer, value.project);
            if (value.requestKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.requestKey);
            }
            BinTools.writeString(writer, value.task);
            BinTools.writeString(writer, value.text);
            if (value.workingRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.workingRevision);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): In {
        if (this !== In_UEBACodec .lazyInstance.value) {
            return In_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 14);
        if (ctx.useIndices && indexCount !== 14) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const lens = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifact = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifactOwner = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifactRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const author = Author_UEBACodec.instance.decode(ctx, reader);
        const evidence = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const ifRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const project = BinTools.readString(reader);
        const requestKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const task = BinTools.readString(reader);
        const text = BinTools.readString(reader);
        const workingRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new In(
            lens,
            verdict,
            revisionReviewed,
            artifact,
            artifactOwner,
            artifactRevision,
            author,
            evidence,
            ifRevision,
            project,
            requestKey,
            task,
            text,
            workingRevision,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return In_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return In_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/TaskService/taskLog#in'
    public baboonTypeIdentifier() {
        return In_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new In_UEBACodec())
    public static get instance(): In_UEBACodec {
        return In_UEBACodec.lazyInstance.value
    }
}