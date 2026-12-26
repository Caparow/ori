import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'
import {TextChange, TextChange_JsonCodec, TextChange_UEBACodec} from './TextChange'

export class TaskPatch implements BaboonGeneratedLatest {
    private readonly _lens: TextChange | undefined;
    private readonly _verdict: TextChange | undefined;
    private readonly _revisionReviewed: TextChange | undefined;
    private readonly _tags: Array<string> | undefined;
    private readonly _addTags: Array<string> | undefined;
    private readonly _removeTags: Array<string> | undefined;
    private readonly _task: string | undefined;
    private readonly _title: string | undefined;
    private readonly _desc: string | undefined;
    private readonly _status: string | undefined;
    private readonly _reason: string | undefined;
    private readonly _options: Array<string> | undefined;
    private readonly _assignee: TextChange | undefined;
    private readonly _next: TextChange | undefined;
    private readonly _position: TextChange | undefined;
    private readonly _acceptance: string | undefined;
    private readonly _workingRevision: string | undefined;
    private readonly _prUrl: TextChange | undefined;
    private readonly _severity: string | undefined;
    private readonly _findingStatus: string | undefined;
    private readonly _evidence: string | undefined;
    private readonly _affected: string | undefined;
    private readonly _blocking: boolean | undefined;
    private readonly _disposition: string | undefined;
    private readonly _artifact: string | undefined;
    private readonly _artifactOwner: string | undefined;
    private readonly _artifactRevision: bigint | undefined;
    private readonly _author: Author | undefined;
    private readonly _ifRevision: bigint | undefined;
    private readonly _requestKey: string | undefined;

    constructor(lens: TextChange | undefined, verdict: TextChange | undefined, revisionReviewed: TextChange | undefined, tags: Array<string> | undefined, addTags: Array<string> | undefined, removeTags: Array<string> | undefined, task: string | undefined, title: string | undefined, desc: string | undefined, status: string | undefined, reason: string | undefined, options: Array<string> | undefined, assignee: TextChange | undefined, next: TextChange | undefined, position: TextChange | undefined, acceptance: string | undefined, workingRevision: string | undefined, prUrl: TextChange | undefined, severity: string | undefined, findingStatus: string | undefined, evidence: string | undefined, affected: string | undefined, blocking: boolean | undefined, disposition: string | undefined, artifact: string | undefined, artifactOwner: string | undefined, artifactRevision: bigint | undefined, author: Author | undefined, ifRevision: bigint | undefined, requestKey: string | undefined) {
        this._lens = lens
        this._verdict = verdict
        this._revisionReviewed = revisionReviewed
        this._tags = tags
        this._addTags = addTags
        this._removeTags = removeTags
        this._task = task
        this._title = title
        this._desc = desc
        this._status = status
        this._reason = reason
        this._options = options
        this._assignee = assignee
        this._next = next
        this._position = position
        this._acceptance = acceptance
        this._workingRevision = workingRevision
        this._prUrl = prUrl
        this._severity = severity
        this._findingStatus = findingStatus
        this._evidence = evidence
        this._affected = affected
        this._blocking = blocking
        this._disposition = disposition
        this._artifact = artifact
        this._artifactOwner = artifactOwner
        this._artifactRevision = artifactRevision
        this._author = author
        this._ifRevision = ifRevision
        this._requestKey = requestKey
    }

    public get lens(): TextChange | undefined {
        return this._lens;
    }
    public get verdict(): TextChange | undefined {
        return this._verdict;
    }
    public get revisionReviewed(): TextChange | undefined {
        return this._revisionReviewed;
    }
    public get tags(): Array<string> | undefined {
        return this._tags;
    }
    public get addTags(): Array<string> | undefined {
        return this._addTags;
    }
    public get removeTags(): Array<string> | undefined {
        return this._removeTags;
    }
    public get task(): string | undefined {
        return this._task;
    }
    public get title(): string | undefined {
        return this._title;
    }
    public get desc(): string | undefined {
        return this._desc;
    }
    public get status(): string | undefined {
        return this._status;
    }
    public get reason(): string | undefined {
        return this._reason;
    }
    public get options(): Array<string> | undefined {
        return this._options;
    }
    public get assignee(): TextChange | undefined {
        return this._assignee;
    }
    public get next(): TextChange | undefined {
        return this._next;
    }
    public get position(): TextChange | undefined {
        return this._position;
    }
    public get acceptance(): string | undefined {
        return this._acceptance;
    }
    public get workingRevision(): string | undefined {
        return this._workingRevision;
    }
    public get prUrl(): TextChange | undefined {
        return this._prUrl;
    }
    public get severity(): string | undefined {
        return this._severity;
    }
    public get findingStatus(): string | undefined {
        return this._findingStatus;
    }
    public get evidence(): string | undefined {
        return this._evidence;
    }
    public get affected(): string | undefined {
        return this._affected;
    }
    public get blocking(): boolean | undefined {
        return this._blocking;
    }
    public get disposition(): string | undefined {
        return this._disposition;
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
    public get author(): Author | undefined {
        return this._author;
    }
    public get ifRevision(): bigint | undefined {
        return this._ifRevision;
    }
    public get requestKey(): string | undefined {
        return this._requestKey;
    }

    public toJSON(): Record<string, unknown> {
        return {
            lens: this._lens !== undefined ? this._lens : undefined,
            verdict: this._verdict !== undefined ? this._verdict : undefined,
            revisionReviewed: this._revisionReviewed !== undefined ? this._revisionReviewed : undefined,
            tags: this._tags !== undefined ? this._tags : undefined,
            addTags: this._addTags !== undefined ? this._addTags : undefined,
            removeTags: this._removeTags !== undefined ? this._removeTags : undefined,
            task: this._task !== undefined ? this._task : undefined,
            title: this._title !== undefined ? this._title : undefined,
            desc: this._desc !== undefined ? this._desc : undefined,
            status: this._status !== undefined ? this._status : undefined,
            reason: this._reason !== undefined ? this._reason : undefined,
            options: this._options !== undefined ? this._options : undefined,
            assignee: this._assignee !== undefined ? this._assignee : undefined,
            next: this._next !== undefined ? this._next : undefined,
            position: this._position !== undefined ? this._position : undefined,
            acceptance: this._acceptance !== undefined ? this._acceptance : undefined,
            workingRevision: this._workingRevision !== undefined ? this._workingRevision : undefined,
            prUrl: this._prUrl !== undefined ? this._prUrl : undefined,
            severity: this._severity !== undefined ? this._severity : undefined,
            findingStatus: this._findingStatus !== undefined ? this._findingStatus : undefined,
            evidence: this._evidence !== undefined ? this._evidence : undefined,
            affected: this._affected !== undefined ? this._affected : undefined,
            blocking: this._blocking !== undefined ? this._blocking : undefined,
            disposition: this._disposition !== undefined ? this._disposition : undefined,
            artifact: this._artifact !== undefined ? this._artifact : undefined,
            artifactOwner: this._artifactOwner !== undefined ? this._artifactOwner : undefined,
            artifactRevision: this._artifactRevision !== undefined ? this._artifactRevision : undefined,
            author: this._author !== undefined ? this._author : undefined,
            ifRevision: this._ifRevision !== undefined ? this._ifRevision : undefined,
            requestKey: this._requestKey !== undefined ? this._requestKey : undefined
        };
    }

    public with(overrides: {lens?: TextChange | undefined; verdict?: TextChange | undefined; revisionReviewed?: TextChange | undefined; tags?: Array<string> | undefined; addTags?: Array<string> | undefined; removeTags?: Array<string> | undefined; task?: string | undefined; title?: string | undefined; desc?: string | undefined; status?: string | undefined; reason?: string | undefined; options?: Array<string> | undefined; assignee?: TextChange | undefined; next?: TextChange | undefined; position?: TextChange | undefined; acceptance?: string | undefined; workingRevision?: string | undefined; prUrl?: TextChange | undefined; severity?: string | undefined; findingStatus?: string | undefined; evidence?: string | undefined; affected?: string | undefined; blocking?: boolean | undefined; disposition?: string | undefined; artifact?: string | undefined; artifactOwner?: string | undefined; artifactRevision?: bigint | undefined; author?: Author | undefined; ifRevision?: bigint | undefined; requestKey?: string | undefined}): TaskPatch {
        return new TaskPatch(
            'lens' in overrides ? overrides.lens! : this._lens,
            'verdict' in overrides ? overrides.verdict! : this._verdict,
            'revisionReviewed' in overrides ? overrides.revisionReviewed! : this._revisionReviewed,
            'tags' in overrides ? overrides.tags! : this._tags,
            'addTags' in overrides ? overrides.addTags! : this._addTags,
            'removeTags' in overrides ? overrides.removeTags! : this._removeTags,
            'task' in overrides ? overrides.task! : this._task,
            'title' in overrides ? overrides.title! : this._title,
            'desc' in overrides ? overrides.desc! : this._desc,
            'status' in overrides ? overrides.status! : this._status,
            'reason' in overrides ? overrides.reason! : this._reason,
            'options' in overrides ? overrides.options! : this._options,
            'assignee' in overrides ? overrides.assignee! : this._assignee,
            'next' in overrides ? overrides.next! : this._next,
            'position' in overrides ? overrides.position! : this._position,
            'acceptance' in overrides ? overrides.acceptance! : this._acceptance,
            'workingRevision' in overrides ? overrides.workingRevision! : this._workingRevision,
            'prUrl' in overrides ? overrides.prUrl! : this._prUrl,
            'severity' in overrides ? overrides.severity! : this._severity,
            'findingStatus' in overrides ? overrides.findingStatus! : this._findingStatus,
            'evidence' in overrides ? overrides.evidence! : this._evidence,
            'affected' in overrides ? overrides.affected! : this._affected,
            'blocking' in overrides ? overrides.blocking! : this._blocking,
            'disposition' in overrides ? overrides.disposition! : this._disposition,
            'artifact' in overrides ? overrides.artifact! : this._artifact,
            'artifactOwner' in overrides ? overrides.artifactOwner! : this._artifactOwner,
            'artifactRevision' in overrides ? overrides.artifactRevision! : this._artifactRevision,
            'author' in overrides ? overrides.author! : this._author,
            'ifRevision' in overrides ? overrides.ifRevision! : this._ifRevision,
            'requestKey' in overrides ? overrides.requestKey! : this._requestKey
        );
    }

    public static fromPlain(obj: {lens: TextChange | undefined; verdict: TextChange | undefined; revisionReviewed: TextChange | undefined; tags: Array<string> | undefined; addTags: Array<string> | undefined; removeTags: Array<string> | undefined; task: string | undefined; title: string | undefined; desc: string | undefined; status: string | undefined; reason: string | undefined; options: Array<string> | undefined; assignee: TextChange | undefined; next: TextChange | undefined; position: TextChange | undefined; acceptance: string | undefined; workingRevision: string | undefined; prUrl: TextChange | undefined; severity: string | undefined; findingStatus: string | undefined; evidence: string | undefined; affected: string | undefined; blocking: boolean | undefined; disposition: string | undefined; artifact: string | undefined; artifactOwner: string | undefined; artifactRevision: bigint | undefined; author: Author | undefined; ifRevision: bigint | undefined; requestKey: string | undefined}): TaskPatch {
        return new TaskPatch(
            obj.lens,
            obj.verdict,
            obj.revisionReviewed,
            obj.tags,
            obj.addTags,
            obj.removeTags,
            obj.task,
            obj.title,
            obj.desc,
            obj.status,
            obj.reason,
            obj.options,
            obj.assignee,
            obj.next,
            obj.position,
            obj.acceptance,
            obj.workingRevision,
            obj.prUrl,
            obj.severity,
            obj.findingStatus,
            obj.evidence,
            obj.affected,
            obj.blocking,
            obj.disposition,
            obj.artifact,
            obj.artifactOwner,
            obj.artifactRevision,
            obj.author,
            obj.ifRevision,
            obj.requestKey
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskPatch.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskPatch.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskPatch'
    public baboonTypeIdentifier() {
        return TaskPatch.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskPatch.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskPatch.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskPatch.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskPatch_JsonCodec {
        return TaskPatch_JsonCodec.instance
    }
    public static binCodec(): TaskPatch_UEBACodec {
        return TaskPatch_UEBACodec.instance
    }
}

export class TaskPatch_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskPatch): unknown {
        if (this !== TaskPatch_JsonCodec.lazyInstance.value) {
          return TaskPatch_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "lens": value.lens === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.lens),
            "verdict": value.verdict === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.verdict),
            "revisionReviewed": value.revisionReviewed === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.revisionReviewed),
            "tags": value.tags === undefined ? null : Array.from(value.tags),
            "addTags": value.addTags === undefined ? null : Array.from(value.addTags),
            "removeTags": value.removeTags === undefined ? null : Array.from(value.removeTags),
            "task": value.task === undefined ? null : value.task,
            "title": value.title === undefined ? null : value.title,
            "desc": value.desc === undefined ? null : value.desc,
            "status": value.status === undefined ? null : value.status,
            "reason": value.reason === undefined ? null : value.reason,
            "options": value.options === undefined ? null : Array.from(value.options),
            "assignee": value.assignee === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.assignee),
            "next": value.next === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.next),
            "position": value.position === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.position),
            "acceptance": value.acceptance === undefined ? null : value.acceptance,
            "workingRevision": value.workingRevision === undefined ? null : value.workingRevision,
            "prUrl": value.prUrl === undefined ? null : TextChange_JsonCodec.instance.encode(BaboonCodecContext.Default, value.prUrl),
            "severity": value.severity === undefined ? null : value.severity,
            "findingStatus": value.findingStatus === undefined ? null : value.findingStatus,
            "evidence": value.evidence === undefined ? null : value.evidence,
            "affected": value.affected === undefined ? null : value.affected,
            "blocking": value.blocking === undefined ? null : value.blocking,
            "disposition": value.disposition === undefined ? null : value.disposition,
            "artifact": value.artifact === undefined ? null : value.artifact,
            "artifactOwner": value.artifactOwner === undefined ? null : value.artifactOwner,
            "artifactRevision": value.artifactRevision === undefined ? null : value.artifactRevision.toString(),
            "author": value.author === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.author),
            "ifRevision": value.ifRevision === undefined ? null : value.ifRevision.toString(),
            "requestKey": value.requestKey === undefined ? null : value.requestKey,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskPatch {
        if (this !== TaskPatch_JsonCodec .lazyInstance.value) {
            return TaskPatch_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskPatch (
            obj["lens"] === undefined || obj["lens"] === null ? undefined : obj["lens"] === undefined || obj["lens"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["lens"]),
            obj["verdict"] === undefined || obj["verdict"] === null ? undefined : obj["verdict"] === undefined || obj["verdict"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["verdict"]),
            obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : obj["revisionReviewed"] === undefined || obj["revisionReviewed"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["revisionReviewed"]),
            obj["tags"] === undefined || obj["tags"] === null ? undefined : obj["tags"] === undefined || obj["tags"] === null ? undefined : (obj["tags"] as unknown[]).map(item => item as string),
            obj["addTags"] === undefined || obj["addTags"] === null ? undefined : obj["addTags"] === undefined || obj["addTags"] === null ? undefined : (obj["addTags"] as unknown[]).map(item => item as string),
            obj["removeTags"] === undefined || obj["removeTags"] === null ? undefined : obj["removeTags"] === undefined || obj["removeTags"] === null ? undefined : (obj["removeTags"] as unknown[]).map(item => item as string),
            obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] === undefined || obj["task"] === null ? undefined : obj["task"] as string,
            obj["title"] === undefined || obj["title"] === null ? undefined : obj["title"] === undefined || obj["title"] === null ? undefined : obj["title"] as string,
            obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] as string,
            obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] === undefined || obj["status"] === null ? undefined : obj["status"] as string,
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["options"] === undefined || obj["options"] === null ? undefined : obj["options"] === undefined || obj["options"] === null ? undefined : (obj["options"] as unknown[]).map(item => item as string),
            obj["assignee"] === undefined || obj["assignee"] === null ? undefined : obj["assignee"] === undefined || obj["assignee"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["assignee"]),
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["next"]),
            obj["position"] === undefined || obj["position"] === null ? undefined : obj["position"] === undefined || obj["position"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["position"]),
            obj["acceptance"] === undefined || obj["acceptance"] === null ? undefined : obj["acceptance"] === undefined || obj["acceptance"] === null ? undefined : obj["acceptance"] as string,
            obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] === undefined || obj["workingRevision"] === null ? undefined : obj["workingRevision"] as string,
            obj["prUrl"] === undefined || obj["prUrl"] === null ? undefined : obj["prUrl"] === undefined || obj["prUrl"] === null ? undefined : TextChange_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["prUrl"]),
            obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] === undefined || obj["severity"] === null ? undefined : obj["severity"] as string,
            obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] === undefined || obj["findingStatus"] === null ? undefined : obj["findingStatus"] as string,
            obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] === undefined || obj["evidence"] === null ? undefined : obj["evidence"] as string,
            obj["affected"] === undefined || obj["affected"] === null ? undefined : obj["affected"] === undefined || obj["affected"] === null ? undefined : obj["affected"] as string,
            obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] === undefined || obj["blocking"] === null ? undefined : obj["blocking"] as boolean,
            obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] as string,
            obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] === undefined || obj["artifact"] === null ? undefined : obj["artifact"] as string,
            obj["artifactOwner"] === undefined || obj["artifactOwner"] === null ? undefined : obj["artifactOwner"] === undefined || obj["artifactOwner"] === null ? undefined : obj["artifactOwner"] as string,
            obj["artifactRevision"] === undefined || obj["artifactRevision"] === null ? undefined : obj["artifactRevision"] === undefined || obj["artifactRevision"] === null ? undefined : BaboonInt64.read(obj["artifactRevision"], "i64/u64"),
            obj["author"] === undefined || obj["author"] === null ? undefined : obj["author"] === undefined || obj["author"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["author"]),
            obj["ifRevision"] === undefined || obj["ifRevision"] === null ? undefined : obj["ifRevision"] === undefined || obj["ifRevision"] === null ? undefined : BaboonInt64.read(obj["ifRevision"], "i64/u64"),
            obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] === undefined || obj["requestKey"] === null ? undefined : obj["requestKey"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskPatch_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskPatch_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskPatch'
    public baboonTypeIdentifier() {
        return TaskPatch_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskPatch_JsonCodec())
    public static get instance(): TaskPatch_JsonCodec {
        return TaskPatch_JsonCodec.lazyInstance.value
    }
}

export class TaskPatch_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskPatch, writer: BaboonBinWriter): void {
        if (this !== TaskPatch_UEBACodec.lazyInstance.value) {
            TaskPatch_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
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
                TextChange_UEBACodec.instance.encode(ctx, value.lens, buffer);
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
                TextChange_UEBACodec.instance.encode(ctx, value.verdict, buffer);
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
                TextChange_UEBACodec.instance.encode(ctx, value.revisionReviewed, buffer);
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
                if (value.tags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.tags).length);
                for (const item of value.tags) {
                    BinTools.writeString(buffer, item);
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
                if (value.addTags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.addTags).length);
                for (const item of value.addTags) {
                    BinTools.writeString(buffer, item);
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
                if (value.removeTags === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.removeTags).length);
                for (const item of value.removeTags) {
                    BinTools.writeString(buffer, item);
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
                if (value.task === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.task);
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
                if (value.title === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.title);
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
                if (value.desc === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.desc);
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
                if (value.status === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.status);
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
                if (value.reason === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.reason);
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
                if (value.options === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.options).length);
                for (const item of value.options) {
                    BinTools.writeString(buffer, item);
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
                if (value.assignee === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.assignee, buffer);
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
                if (value.next === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.next, buffer);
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
                if (value.position === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.position, buffer);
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
                if (value.acceptance === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.acceptance);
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
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.prUrl === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.prUrl, buffer);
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
                if (value.severity === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.severity);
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
                if (value.findingStatus === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.findingStatus);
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
                if (value.affected === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.affected);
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
                if (value.blocking === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.blocking);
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
                if (value.disposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.disposition);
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
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.lens === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.lens, writer);
            }
            if (value.verdict === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.verdict, writer);
            }
            if (value.revisionReviewed === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.revisionReviewed, writer);
            }
            if (value.tags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.tags).length);
                for (const item of value.tags) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.addTags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.addTags).length);
                for (const item of value.addTags) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.removeTags === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.removeTags).length);
                for (const item of value.removeTags) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.task === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.task);
            }
            if (value.title === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.title);
            }
            if (value.desc === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.desc);
            }
            if (value.status === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.status);
            }
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
            if (value.options === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.options).length);
                for (const item of value.options) {
                    BinTools.writeString(writer, item);
                }
            }
            if (value.assignee === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.assignee, writer);
            }
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.next, writer);
            }
            if (value.position === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.position, writer);
            }
            if (value.acceptance === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.acceptance);
            }
            if (value.workingRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.workingRevision);
            }
            if (value.prUrl === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                TextChange_UEBACodec.instance.encode(ctx, value.prUrl, writer);
            }
            if (value.severity === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.severity);
            }
            if (value.findingStatus === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.findingStatus);
            }
            if (value.evidence === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.evidence);
            }
            if (value.affected === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.affected);
            }
            if (value.blocking === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.blocking);
            }
            if (value.disposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.disposition);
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
            if (value.author === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.author, writer);
            }
            if (value.ifRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.ifRevision);
            }
            if (value.requestKey === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.requestKey);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskPatch {
        if (this !== TaskPatch_UEBACodec .lazyInstance.value) {
            return TaskPatch_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 30);
        if (ctx.useIndices && indexCount !== 30) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const lens = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const verdict = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const revisionReviewed = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const tags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const addTags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const removeTags = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const task = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const title = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const desc = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const status = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const options = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader)));
        const assignee = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const next = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const position = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const acceptance = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const workingRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const prUrl = (BinTools.readByte(reader) === 0 ? undefined : TextChange_UEBACodec.instance.decode(ctx, reader));
        const severity = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const findingStatus = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const evidence = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const affected = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const blocking = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const disposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifact = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifactOwner = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const artifactRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const author = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const ifRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const requestKey = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new TaskPatch(
            lens,
            verdict,
            revisionReviewed,
            tags,
            addTags,
            removeTags,
            task,
            title,
            desc,
            status,
            reason,
            options,
            assignee,
            next,
            position,
            acceptance,
            workingRevision,
            prUrl,
            severity,
            findingStatus,
            evidence,
            affected,
            blocking,
            disposition,
            artifact,
            artifactOwner,
            artifactRevision,
            author,
            ifRevision,
            requestKey,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskPatch_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskPatch_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskPatch'
    public baboonTypeIdentifier() {
        return TaskPatch_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskPatch_UEBACodec())
    public static get instance(): TaskPatch_UEBACodec {
        return TaskPatch_UEBACodec.lazyInstance.value
    }
}